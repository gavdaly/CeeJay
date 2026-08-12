use anyhow::Result;
use sqlx::{Pool, Sqlite};
use std::path::Path;

use crate::duplicates::{import_file, ImportResult};
use crate::report::IngestFailure;
use crate::storage::FileStorageService;

#[derive(Debug, Clone)]
pub struct RegisteredFile {
    pub file_id: String,
    pub mime_type: String,
    pub file_kind: String,
    pub collection: String,
    pub original_path: std::path::PathBuf,
}

#[derive(Debug, Clone)]
pub enum RegistrationResult {
    Imported(RegisteredFile),
    Duplicate(RegisteredFile),
}

#[derive(Debug, Clone)]
pub struct RegistrationReport {
    pub imported: usize,
    pub duplicates: usize,
    pub failures: Vec<IngestFailure>,
    pub files: Vec<RegistrationResult>,
}

/// Register a batch of discovered files: hashes each, stores the original,
/// and inserts a row into the `files` table when the hash is new. Each entry
/// carries its own collection (inferred from the inbox folder). Returns a
/// file ID for every processed file (existing or new) so downstream parsers
/// can attach their own records.
///
/// # Errors
///
/// Per-file failures are collected in the report rather than returned; this
/// function errors only on unexpected internal failures.
pub async fn register_files(
    pool: &Pool<Sqlite>,
    storage: &FileStorageService,
    paths: &[(std::path::PathBuf, String)],
) -> Result<RegistrationReport> {
    let mut imported = 0usize;
    let mut duplicates = 0usize;
    let mut failures = Vec::new();
    let mut files = Vec::with_capacity(paths.len());

    for (path, collection) in paths {
        match import_file(pool, storage, path, collection, "inbox").await {
            Ok(ImportResult::Imported(stored)) => {
                imported += 1;
                files.push(RegistrationResult::Imported(RegisteredFile {
                    file_id: stored.file_id,
                    mime_type: stored.mime_type,
                    file_kind: stored.file_kind,
                    collection: collection.clone(),
                    original_path: path.clone(),
                }));
            }
            Ok(ImportResult::Duplicate(record)) => {
                duplicates += 1;
                files.push(RegistrationResult::Duplicate(RegisteredFile {
                    file_id: record.id,
                    mime_type: record.mime_type,
                    file_kind: record.file_kind,
                    collection: collection.clone(),
                    original_path: path.clone(),
                }));
            }
            Err(err) => {
                let failure = IngestFailure {
                    path: path.to_string_lossy().to_string(),
                    reason: err.to_string(),
                };
                tracing::warn!(path = %path.display(), error = %err, "Failed to register file");
                failures.push(failure);
            }
        }
    }

    Ok(RegistrationReport {
        imported,
        duplicates,
        failures,
        files,
    })
}

/// Look up the file ID for a registered file (used by downstream parsers).
///
/// # Errors
///
/// Returns an error if the files table query fails.
pub async fn file_id_by_path(pool: &Pool<Sqlite>, original_path: &Path) -> Result<Option<String>> {
    let id: Option<String> = sqlx::query_scalar(
        "SELECT id FROM files WHERE original_path = ? ORDER BY created_at DESC LIMIT 1",
    )
    .bind(original_path.to_string_lossy().to_string())
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Database;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_register_files_inserts_and_dedupes() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("register.sqlite");
        let db = Database::connect(&db_path).await.unwrap();
        db.run_migrations().await.unwrap();

        let src_dir = dir.path().join("src");
        let originals_dir = dir.path().join("originals");
        std::fs::create_dir_all(&src_dir).unwrap();

        let storage = FileStorageService::new(&originals_dir);
        let a = src_dir.join("letter.txt");
        let b = src_dir.join("photo.jpg");
        std::fs::write(&a, "hello letter").unwrap();
        std::fs::write(&b, b"\xff\xd8\xff\xe0fakejpeg").unwrap();

        let paths = vec![
            (a.clone(), "household_documents".to_string()),
            (b.clone(), "household_documents".to_string()),
        ];
        let report = register_files(db.pool(), &storage, &paths).await.unwrap();

        assert_eq!(report.imported, 2);
        assert_eq!(report.duplicates, 0);
        assert_eq!(report.files.len(), 2);

        let second = register_files(db.pool(), &storage, &paths).await.unwrap();
        assert_eq!(second.imported, 0);
        assert_eq!(second.duplicates, 2);
        assert_eq!(second.files.len(), 2);
    }

    #[tokio::test]
    async fn test_register_files_returns_file_id() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("register_id.sqlite");
        let db = Database::connect(&db_path).await.unwrap();
        db.run_migrations().await.unwrap();

        let src_dir = dir.path().join("src");
        let originals_dir = dir.path().join("originals");
        std::fs::create_dir_all(&src_dir).unwrap();

        let storage = FileStorageService::new(&originals_dir);
        let a = src_dir.join("note.md");
        std::fs::write(&a, "# note").unwrap();

        let paths = vec![(a.clone(), "household_documents".to_string())];
        let report = register_files(db.pool(), &storage, &paths).await.unwrap();
        assert_eq!(report.imported, 1);

        let id = file_id_by_path(db.pool(), &a).await.unwrap();
        assert!(id.is_some());
    }
}
