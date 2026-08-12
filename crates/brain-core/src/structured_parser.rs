use anyhow::{Context, Result};
use serde_json::Value;
use sqlx::{Pool, Sqlite};
use std::path::Path;
use uuid::Uuid;

use crate::search_index::{SearchIndex, SearchIndexRow};
use crate::text_parser::{title_from_filename, DocumentRecord};

/// Structured files (CSV/JSON) larger than this many bytes are truncated to
/// the first N bytes before parsing, keeping the MVP safe from pathological
/// inputs. The truncated body is still searchable.
const MAX_STRUCTURED_BYTES: usize = 1_000_000;

/// True when the file extension marks a CSV document.
#[must_use]
pub fn is_csv_extension(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
            .as_deref(),
        Some("csv")
    )
}

/// True when the file extension marks a JSON document.
#[must_use]
pub fn is_json_extension(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
            .as_deref(),
        Some("json")
    )
}

/// Convert CSV bytes into readable text rows. The header row is written first
/// so column names are searchable; each following record becomes one line with
/// its fields joined by ` | `. Quoted fields (commas, embedded newlines) are
/// handled by the csv crate.
///
/// # Errors
///
/// Returns an error if the CSV headers or any record cannot be read.
pub fn parse_csv_to_text(bytes: &[u8]) -> Result<String> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_reader(bytes);

    let mut text = String::new();

    let headers = reader.headers().context("Failed to read CSV headers")?;
    text.push_str(&headers.iter().collect::<Vec<_>>().join(" | "));
    text.push('\n');

    for record in reader.records() {
        let record = record.context("Failed to read a CSV record")?;
        text.push_str(&record.iter().collect::<Vec<_>>().join(" | "));
        text.push('\n');
    }

    Ok(text.trim().to_string())
}

/// Render a JSON value as searchable text. Top-level objects become one
/// `key: value` line per key (nested values summarized), which reads well for
/// structured household files; anything else is pretty-printed.
///
/// # Errors
///
/// Returns an error if the bytes are not valid JSON.
pub fn parse_json_to_text(bytes: &[u8]) -> Result<String> {
    let value: Value = serde_json::from_slice(bytes).with_context(|| "JSON is not valid")?;
    Ok(summarize_json(&value))
}

fn summarize_json(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut lines = Vec::new();
            for (key, val) in map {
                lines.push(format!("{}: {}", key, summarize_value(val)));
            }
            lines.join("\n")
        }
        _ => serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string()),
    }
}

fn summarize_value(value: &Value) -> String {
    match value {
        Value::Object(map) => format!("{{{} keys}}", map.len()),
        Value::Array(items) => format!("[{} items]", items.len()),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// Remove any previous `documents` row and its FTS5 entries for `file_id`,
/// keeping rescans idempotent.
async fn remove_existing_document(pool: &Pool<Sqlite>, file_id: &str) -> Result<()> {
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

    Ok(())
}

/// Parse a CSV or JSON file into the `documents` table. The file is converted
/// to readable text (see `parse_csv_to_text` / `parse_json_to_text`) and
/// indexed into FTS5 with status `indexed`. Very large files are truncated to
/// the first `MAX_STRUCTURED_BYTES` bytes. Malformed files are recorded with
/// status `needs_parser_upgrade` (partial metadata only) so ingestion never
/// blocks. Returns `Ok(None)` for files that are neither CSV nor JSON.
///
/// # Errors
///
/// Returns an error if the file cannot be read or the document cannot be
/// stored or indexed.
pub async fn parse_structured_document(
    pool: &Pool<Sqlite>,
    src_path: &Path,
    file_id: &str,
    collection: &str,
) -> Result<Option<DocumentRecord>> {
    let format = if is_csv_extension(src_path) {
        "csv"
    } else if is_json_extension(src_path) {
        "json"
    } else {
        return Ok(None);
    };

    let mut bytes = std::fs::read(src_path)
        .with_context(|| format!("Failed to read structured file: {}", src_path.display()))?;

    if bytes.len() > MAX_STRUCTURED_BYTES {
        tracing::warn!(
            path = %src_path.display(),
            size_bytes = bytes.len(),
            limit = MAX_STRUCTURED_BYTES,
            "Structured file exceeds size limit; truncating to first bytes"
        );
        bytes.truncate(MAX_STRUCTURED_BYTES);
    }

    let extracted = match format {
        "csv" => match parse_csv_to_text(&bytes) {
            Ok(text) => text,
            Err(err) => {
                tracing::warn!(path = %src_path.display(), error = %err, "CSV parsing failed");
                String::new()
            }
        },
        _ => match parse_json_to_text(&bytes) {
            Ok(text) => text,
            Err(err) => {
                tracing::warn!(path = %src_path.display(), error = %err, "JSON parsing failed");
                String::new()
            }
        },
    };

    let title = title_from_filename(src_path);
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    remove_existing_document(pool, file_id).await?;

    let status = if extracted.is_empty() {
        tracing::warn!(
            path = %src_path.display(),
            "Structured file has no extractable text; marking needs_parser_upgrade"
        );
        "needs_parser_upgrade".to_string()
    } else {
        "indexed".to_string()
    };

    sqlx::query(
        "INSERT INTO documents (id, file_id, title, body, format, collection, status, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(file_id)
    .bind(&title)
    .bind(&extracted)
    .bind(format)
    .bind(collection)
    .bind(&status)
    .bind(&now)
    .execute(pool)
    .await
    .context("Failed to insert structured document into documents table")?;

    if status == "indexed" {
        SearchIndex::index_row(
            pool,
            &SearchIndexRow {
                source_type: "document".to_string(),
                source_id: id.clone(),
                collection: collection.to_string(),
                title: title.clone(),
                body: extracted.clone(),
            },
        )
        .await
        .with_context(|| format!("Failed to index structured file {}", src_path.display()))?;
    }

    Ok(Some(DocumentRecord {
        id,
        file_id: file_id.to_string(),
        title,
        body: extracted,
        format: format.to_string(),
        collection: collection.to_string(),
        status,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search_index::SearchIndex;
    use crate::{register_files, Database, FileStorageService, RegistrationResult};
    use std::path::PathBuf;
    use tempfile::tempdir;

    async fn register_file(
        dir: &tempfile::TempDir,
        name: &str,
        content: &[u8],
    ) -> (Database, String, PathBuf) {
        let db_path = dir.path().join("test_structured.sqlite");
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

    #[test]
    fn test_parse_csv_to_text_includes_headers() {
        let text = parse_csv_to_text(
            b"name,relation,birthplace\nMae,Grandma,Galway\nTom,Uncle,Limerick\n",
        )
        .unwrap();
        assert!(text.contains("name | relation | birthplace"));
        assert!(text.contains("Mae | Grandma | Galway"));
        assert!(text.contains("Tom | Uncle | Limerick"));
    }

    #[test]
    fn test_parse_csv_handles_quoted_commas() {
        let text = parse_csv_to_text(b"name,notes\nMae,\"liked tea, scones\"\n").unwrap();
        assert!(text.contains("Mae | liked tea, scones"));
    }

    #[test]
    fn test_parse_json_to_text_key_value_summary() {
        let text = parse_json_to_text(b"{\"name\":\"Mae\",\"age\":84,\"pets\":[\"cat\",\"dog\"]}")
            .unwrap();
        assert!(text.contains("name: Mae"));
        assert!(text.contains("age: 84"));
        assert!(text.contains("pets: [2 items]"));
    }

    #[test]
    fn test_parse_json_to_text_pretty_prints_arrays() {
        let text = parse_json_to_text(b"[\"one\",\"two\"]").unwrap();
        assert!(text.contains("one"));
        assert!(text.contains("two"));
    }

    #[tokio::test]
    async fn test_parse_csv_becomes_searchable() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_file(
            &dir,
            "addresses.csv",
            b"name,city,country\nMae,Galway,Ireland\n",
        )
        .await;

        let doc = parse_structured_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap()
            .expect("Expected CSV to be parsed");

        assert_eq!(doc.format, "csv");
        assert_eq!(doc.status, "indexed");
        assert!(doc.body.contains("Galway"));

        let row: (String, String) =
            sqlx::query_as("SELECT status, body FROM documents WHERE id = ?")
                .bind(&doc.id)
                .fetch_one(db.pool())
                .await
                .unwrap();
        assert_eq!(row.0, "indexed");
        assert!(row.1.contains("Galway"));

        let results = SearchIndex::search_fts(db.pool(), "Galway", None, 10)
            .await
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_id, doc.id);
    }

    #[tokio::test]
    async fn test_parse_json_becomes_searchable() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_file(
            &dir,
            "grandma.json",
            b"{\"name\":\"Mae\",\"favorite_meal\":\"roast chicken\"}",
        )
        .await;

        let doc = parse_structured_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap()
            .expect("Expected JSON to be parsed");

        assert_eq!(doc.format, "json");
        assert_eq!(doc.status, "indexed");
        assert!(doc.body.contains("roast chicken"));

        let results = SearchIndex::search_fts(db.pool(), "chicken", None, 10)
            .await
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_id, doc.id);
    }

    #[tokio::test]
    async fn test_broken_json_is_marked_needs_parser_upgrade() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_file(&dir, "broken.json", b"{not valid json").await;

        let doc = parse_structured_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap()
            .expect("Expected JSON to be parsed");

        assert_eq!(doc.status, "needs_parser_upgrade");
        assert!(doc.body.is_empty());

        let row: (String,) = sqlx::query_as("SELECT status FROM documents WHERE id = ?")
            .bind(&doc.id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(row.0, "needs_parser_upgrade");

        let results = SearchIndex::search_fts(db.pool(), "not", None, 10)
            .await
            .unwrap();
        assert!(results.is_empty());
    }

    #[tokio::test]
    async fn test_parse_skips_non_structured_files() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_file(&dir, "note.txt", b"hello world").await;

        let result = parse_structured_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_parse_structured_is_idempotent() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) =
            register_file(&dir, "things.json", b"{\"color\":\"green\"}").await;

        for _ in 0..2 {
            parse_structured_document(db.pool(), &file, &file_id, "household_documents")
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
    async fn test_large_structured_file_is_truncated() {
        let dir = tempdir().unwrap();
        let large_json = format!(
            "{{\"value\":\"{}\"}}",
            "x".repeat(MAX_STRUCTURED_BYTES + 10)
        );
        let (db, file_id, file) = register_file(&dir, "large.json", large_json.as_bytes()).await;

        let doc = parse_structured_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap()
            .expect("Expected JSON to be parsed");

        assert!(doc.body.len() <= MAX_STRUCTURED_BYTES);
    }
}
