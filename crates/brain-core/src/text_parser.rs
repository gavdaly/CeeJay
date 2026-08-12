use anyhow::{Context, Result};
use sqlx::{Pool, Sqlite};
use std::path::Path;
use uuid::Uuid;

use crate::search_index::{SearchIndex, SearchIndexRow};

#[derive(Debug, Clone)]
pub struct DocumentRecord {
    pub id: String,
    pub file_id: String,
    pub title: String,
    pub body: String,
    pub format: String,
    pub collection: String,
    pub status: String,
}

/// True when the file extension marks a plain-text or Markdown document.
#[must_use]
pub fn is_text_extension(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
            .as_deref(),
        Some("txt" | "md" | "markdown")
    )
}

/// Fall back to the filename stem (without extension) as the document title.
#[must_use]
pub fn title_from_filename(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().trim().to_string())
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| "Untitled document".to_string())
}

/// Prefer a Markdown H1 heading from the content when present; otherwise fall
/// back to the filename stem.
fn infer_document_title(path: &Path, body: &str) -> String {
    for line in body.lines() {
        if let Some(heading) = line.strip_prefix("# ") {
            let heading = heading.trim();
            if !heading.is_empty() {
                return heading.to_string();
            }
        }
    }
    title_from_filename(path)
}

fn format_for_path(path: &Path) -> String {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_lowercase)
        .as_deref()
    {
        Some("md" | "markdown") => "markdown".to_string(),
        _ => "plain".to_string(),
    }
}

/// Parse a plain-text or Markdown file into the `documents` table and the FTS5
/// search index. Returns `Ok(None)` when the file is not a text document so
/// callers can skip it. Re-parsing the same `file_id` replaces the previous
/// document row, keeping scans idempotent.
///
/// # Errors
///
/// Returns an error if the file cannot be read, the document row cannot be
/// stored, or the FTS5 index update fails.
pub async fn parse_text_document(
    pool: &Pool<Sqlite>,
    src_path: &Path,
    file_id: &str,
    collection: &str,
) -> Result<Option<DocumentRecord>> {
    if !is_text_extension(src_path) {
        return Ok(None);
    }

    let body = std::fs::read_to_string(src_path)
        .with_context(|| format!("Failed to read UTF-8 text file: {}", src_path.display()))?;

    let title = infer_document_title(src_path, &body);
    let format = format_for_path(src_path);
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    let old_ids: Vec<String> = sqlx::query_scalar("SELECT id FROM documents WHERE file_id = ?")
        .bind(file_id)
        .fetch_all(pool)
        .await
        .context("Failed to find previous document rows")?;
    for old_id in &old_ids {
        SearchIndex::delete_source(pool, "document", old_id).await?;
    }

    sqlx::query("DELETE FROM documents WHERE file_id = ?")
        .bind(file_id)
        .execute(pool)
        .await
        .context("Failed to remove previous document row")?;

    sqlx::query(
        "INSERT INTO documents (id, file_id, title, body, format, collection, status, created_at)
         VALUES (?, ?, ?, ?, ?, ?, 'indexed', ?)",
    )
    .bind(&id)
    .bind(file_id)
    .bind(&title)
    .bind(&body)
    .bind(&format)
    .bind(collection)
    .bind(&now)
    .execute(pool)
    .await
    .context("Failed to insert document into documents table")?;

    SearchIndex::index_row(
        pool,
        &SearchIndexRow {
            source_type: "document".to_string(),
            source_id: id.clone(),
            collection: collection.to_string(),
            title: title.clone(),
            body: body.clone(),
        },
    )
    .await
    .with_context(|| format!("Failed to index document {}", src_path.display()))?;

    Ok(Some(DocumentRecord {
        id,
        file_id: file_id.to_string(),
        title,
        body,
        format,
        collection: collection.to_string(),
        status: "indexed".to_string(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search_index::SearchIndex;
    use crate::{register_files, Database, FileStorageService, RegistrationResult};
    use std::path::PathBuf;
    use tempfile::tempdir;

    async fn register_text_file(
        dir: &tempfile::TempDir,
        name: &str,
        content: &str,
    ) -> (Database, String, PathBuf) {
        let db_path = dir.path().join("test_text.sqlite");
        let db = Database::connect(&db_path).await.unwrap();
        db.run_migrations().await.unwrap();

        let src_dir = dir.path().join("src");
        let originals_dir = dir.path().join("originals");
        std::fs::create_dir_all(&src_dir).unwrap();

        let file = src_dir.join(name);
        std::fs::write(&file, content).unwrap();

        let storage = FileStorageService::new(&originals_dir);
        let paths = vec![(file.clone(), "household_documents".to_string())];
        let report = register_files(db.pool(), &storage, &paths).await.unwrap();

        let registered = match &report.files[0] {
            RegistrationResult::Imported(f) | RegistrationResult::Duplicate(f) => f.clone(),
        };
        (db, registered.file_id, file)
    }

    #[tokio::test]
    async fn test_parse_text_file_becomes_searchable() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_text_file(
            &dir,
            "recipe.txt",
            "Grandma loved baking apple pies every Sunday.",
        )
        .await;

        let doc = parse_text_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap()
            .expect("Expected document to be parsed");

        assert_eq!(doc.title, "recipe");
        assert_eq!(doc.format, "plain");

        let row: (String,) = sqlx::query_as("SELECT title FROM documents WHERE id = ?")
            .bind(&doc.id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(row.0, "recipe");

        let results = SearchIndex::search_fts(db.pool(), "baking", None, 10)
            .await
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_type, "document");
        assert_eq!(results[0].source_id, doc.id);
    }

    #[tokio::test]
    async fn test_parse_markdown_uses_h1_title() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_text_file(
            &dir,
            "notes.md",
            "# Family Recipe\n\nGrandma's apple pie rules.\n",
        )
        .await;

        let doc = parse_text_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap()
            .unwrap();

        assert_eq!(doc.title, "Family Recipe");
        assert_eq!(doc.format, "markdown");
    }

    #[tokio::test]
    async fn test_parse_is_idempotent() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) =
            register_text_file(&dir, "letter.txt", "A precious memory.").await;

        for _ in 0..2 {
            parse_text_document(db.pool(), &file, &file_id, "household_documents")
                .await
                .unwrap()
                .unwrap();
        }

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM documents WHERE file_id = ?")
            .bind(&file_id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(count, 1);

        let index_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM search_index WHERE source_type = 'document'")
                .fetch_one(db.pool())
                .await
                .unwrap();
        assert_eq!(index_count, 1);
    }

    #[tokio::test]
    async fn test_parse_skips_non_text_files() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_text_file(&dir, "photo.jpg", "not a real jpeg").await;

        let result = parse_text_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap();
        assert!(result.is_none());
    }
}
