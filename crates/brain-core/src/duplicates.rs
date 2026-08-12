use anyhow::{Context, Result};
use sqlx::{Pool, Sqlite};
use std::path::Path;

use crate::hashing;
use crate::storage::{FileStorageService, StoredFileResult};

#[derive(Debug, Clone, PartialEq)]
pub struct FileRecord {
    pub id: String,
    pub sha256: String,
    pub original_name: String,
    pub original_path: String,
    pub stored_path: String,
    pub size_bytes: i64,
    pub collection: String,
    pub mime_type: String,
    pub file_kind: String,
}

#[derive(Debug, Clone)]
pub enum ImportResult {
    Imported(StoredFileResult),
    Duplicate(FileRecord),
}

/// Look up the most recent file record matching a SHA-256 digest, used to
/// detect duplicate imports.
///
/// # Errors
///
/// Returns an error if the files table query fails.
pub async fn find_existing_by_sha256(
    pool: &Pool<Sqlite>,
    sha256: &str,
) -> Result<Option<FileRecord>> {
    let row = sqlx::query_as::<_, (String, String, String, String, String, i64, String, String, String)>(
        "SELECT id, sha256, original_name, original_path, stored_path, size_bytes, collection, mime_type, file_kind
         FROM files WHERE sha256 = ?",
    )
    .bind(sha256)
    .fetch_optional(pool)
    .await
    .context("Failed to query files table by sha256")?;

    Ok(row.map(
        |(
            id,
            sha256,
            original_name,
            original_path,
            stored_path,
            size_bytes,
            collection,
            mime_type,
            file_kind,
        )| {
            FileRecord {
                id,
                sha256,
                original_name,
                original_path,
                stored_path,
                size_bytes,
                collection,
                mime_type,
                file_kind,
            }
        },
    ))
}

/// Insert a `files` row for a stored original, recording provenance metadata.
///
/// # Errors
///
/// Returns an error if the insert query fails.
pub async fn register_file(
    pool: &Pool<Sqlite>,
    stored: &StoredFileResult,
    original_path: &Path,
    collection: &str,
    mime_type: &str,
    file_kind: &str,
    source_type: &str,
) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    let size_bytes = i64::try_from(stored.size_bytes).context("file size does not fit in i64")?;
    sqlx::query(
        "INSERT INTO files
         (id, sha256, original_name, original_path, stored_path, mime_type, file_kind, collection, size_bytes, source_type, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&stored.file_id)
    .bind(&stored.sha256)
    .bind(&stored.original_name)
    .bind(original_path.to_string_lossy().to_string())
    .bind(stored.stored_path.to_string_lossy().to_string())
    .bind(mime_type)
    .bind(file_kind)
    .bind(collection)
    .bind(size_bytes)
    .bind(source_type)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .context("Failed to register file in files table")?;

    Ok(())
}

/// Copy `src_path` into storage (skipping files whose SHA-256 already exists)
/// and register it in the `files` table.
///
/// # Errors
///
/// Returns an error if the source does not exist, cannot be hashed or copied,
/// or the file row cannot be registered.
pub async fn import_file(
    pool: &Pool<Sqlite>,
    storage: &FileStorageService,
    src_path: &Path,
    collection: &str,
    source_type: &str,
) -> Result<ImportResult> {
    if !src_path.exists() {
        anyhow::bail!("Source file does not exist: {}", src_path.display());
    }

    let sha256 = hashing::sha256_hex(src_path)?;

    if let Some(existing) = find_existing_by_sha256(pool, &sha256).await? {
        return Ok(ImportResult::Duplicate(existing));
    }

    let stored = storage.store_original(src_path)?;

    register_file(
        pool,
        &stored,
        src_path,
        collection,
        &stored.mime_type,
        &stored.file_kind,
        source_type,
    )
    .await?;

    Ok(ImportResult::Imported(stored))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Database;
    use tempfile::tempdir;
    use uuid::Uuid;

    async fn insert_file_record(pool: &Pool<Sqlite>, sha256: &str, original_name: &str) {
        let now = "2026-08-10T00:00:00Z";
        sqlx::query(
            "INSERT INTO files
             (id, sha256, original_name, original_path, stored_path, mime_type, file_kind, collection, size_bytes, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(sha256)
        .bind(original_name)
        .bind(format!("/orig/{original_name}"))
        .bind(format!("/stored/{original_name}"))
        .bind("text/plain")
        .bind("document")
        .bind("household_documents")
        .bind(0i64)
        .bind(now)
        .bind(now)
        .execute(pool)
        .await
        .expect("Failed to insert file record");
    }

    #[tokio::test]
    async fn test_find_existing_by_sha256() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test_duplicates.sqlite");

        let db = Database::connect(&db_path)
            .await
            .expect("Failed to connect");
        db.run_migrations().await.expect("Failed to run migrations");

        let sha = "a".repeat(64);
        insert_file_record(db.pool(), &sha, "existing.txt").await;

        let found = find_existing_by_sha256(db.pool(), &sha)
            .await
            .expect("Query failed");
        assert_eq!(found.unwrap().original_name, "existing.txt");

        let missing = find_existing_by_sha256(db.pool(), &"b".repeat(64))
            .await
            .expect("Query failed");
        assert!(missing.is_none());
    }

    #[tokio::test]
    async fn test_import_file_detects_duplicate() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test_import.sqlite");

        let db = Database::connect(&db_path)
            .await
            .expect("Failed to connect");
        db.run_migrations().await.expect("Failed to run migrations");

        let src_dir = dir.path().join("src");
        let originals_dir = dir.path().join("originals");
        std::fs::create_dir_all(&src_dir).unwrap();

        let storage = FileStorageService::new(&originals_dir);
        let src_file = src_dir.join("family_letter.txt");
        std::fs::write(&src_file, "Dear family, this is a precious memory.").unwrap();

        let first = import_file(
            db.pool(),
            &storage,
            &src_file,
            "household_documents",
            "inbox",
        )
        .await
        .expect("First import failed");

        assert!(matches!(first, ImportResult::Imported(_)));
        assert_eq!(std::fs::read_dir(&originals_dir).unwrap().count(), 1);

        let second = import_file(
            db.pool(),
            &storage,
            &src_file,
            "household_documents",
            "inbox",
        )
        .await
        .expect("Second import failed");

        assert!(matches!(second, ImportResult::Duplicate(_)));
        assert_eq!(std::fs::read_dir(&originals_dir).unwrap().count(), 1);

        let different = src_dir.join("different.txt");
        std::fs::write(&different, "A completely different memory.").unwrap();
        let third = import_file(
            db.pool(),
            &storage,
            &different,
            "household_documents",
            "inbox",
        )
        .await
        .expect("Third import failed");

        assert!(matches!(third, ImportResult::Imported(_)));
        assert_eq!(std::fs::read_dir(&originals_dir).unwrap().count(), 2);
    }
}
