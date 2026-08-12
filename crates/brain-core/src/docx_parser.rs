use anyhow::{Context, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use sqlx::{Pool, Sqlite};
use std::io::Read;
use std::path::Path;
use uuid::Uuid;

use crate::search_index::{SearchIndex, SearchIndexRow};
use crate::text_parser::{title_from_filename, DocumentRecord};

/// True when the file extension marks a DOCX document.
#[must_use]
pub fn is_docx_extension(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
            .as_deref(),
        Some("docx")
    )
}

/// Extract the visible text of a DOCX file. A DOCX is a ZIP archive whose main
/// body lives in `word/document.xml`; the text is carried by `<w:t>` elements
/// inside `<w:p>` paragraphs. Returns an empty string when no text can be
/// extracted (for example when the archive or the XML is malformed).
///
/// # Errors
///
/// Returns an error if the DOCX is not a valid ZIP archive, lacks
/// `word/document.xml`, or the XML cannot be parsed.
pub fn extract_docx_text(bytes: &[u8]) -> Result<String> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .with_context(|| "DOCX is not a valid ZIP archive")?;
    let mut document_xml = archive
        .by_name("word/document.xml")
        .with_context(|| "DOCX has no word/document.xml entry")?;

    let mut xml = Vec::new();
    document_xml
        .read_to_end(&mut xml)
        .context("Failed to read word/document.xml from DOCX archive")?;

    let mut reader = Reader::from_reader(&xml[..]);
    reader.config_mut().trim_text(true);

    let mut text = String::new();
    let mut in_text = false;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                if e.local_name().as_ref() == b"t" {
                    in_text = true;
                }
            }
            Ok(Event::Text(e)) if in_text => {
                text.push_str(&e.unescape()?);
            }
            Ok(Event::End(e)) => {
                if e.local_name().as_ref() == b"t" {
                    in_text = false;
                } else if e.local_name().as_ref() == b"p" {
                    text.push('\n');
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(err).context("Failed to parse word/document.xml"),
            _ => {}
        }
        buf.clear();
    }

    Ok(text.trim().to_string())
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

/// Parse a DOCX into the `documents` table. When the text extracts cleanly the
/// document is stored with status `indexed` and indexed into FTS5. When the
/// archive or XML cannot be read the document is still recorded with status
/// `needs_parser_upgrade` (partial metadata only) so ingestion never blocks on
/// a malformed DOCX. Returns `Ok(None)` for files that are not DOCX.
///
/// # Errors
///
/// Returns an error if the DOCX cannot be read or the document cannot be
/// stored or indexed.
pub async fn parse_docx_document(
    pool: &Pool<Sqlite>,
    src_path: &Path,
    file_id: &str,
    collection: &str,
) -> Result<Option<DocumentRecord>> {
    if !is_docx_extension(src_path) {
        return Ok(None);
    }

    let bytes = std::fs::read(src_path)
        .with_context(|| format!("Failed to read DOCX file: {}", src_path.display()))?;

    let extracted = match extract_docx_text(&bytes) {
        Ok(text) => text,
        Err(err) => {
            tracing::warn!(path = %src_path.display(), error = %err, "DOCX extraction failed");
            String::new()
        }
    };

    let title = title_from_filename(src_path);
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    remove_existing_document(pool, file_id).await?;

    let status = if extracted.is_empty() {
        tracing::warn!(
            path = %src_path.display(),
            "DOCX has no extractable text; marking needs_parser_upgrade"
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
    .bind("docx")
    .bind(collection)
    .bind(&status)
    .bind(&now)
    .execute(pool)
    .await
    .context("Failed to insert DOCX into documents table")?;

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
        .with_context(|| format!("Failed to index DOCX {}", src_path.display()))?;
    }

    Ok(Some(DocumentRecord {
        id,
        file_id: file_id.to_string(),
        title,
        body: extracted,
        format: "docx".to_string(),
        collection: collection.to_string(),
        status,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search_index::SearchIndex;
    use crate::{register_files, Database, FileStorageService, RegistrationResult};
    use std::io::Write;
    use std::path::PathBuf;
    use tempfile::tempdir;

    /// Build a minimal but valid DOCX archive whose body is `text`.
    fn minimal_docx_bytes(text: &str) -> Vec<u8> {
        let cursor = std::io::Cursor::new(Vec::new());
        let mut zip_writer = zip::ZipWriter::new(cursor);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);

        let document_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
             <w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
             <w:body><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:body></w:document>"
        );
        zip_writer.start_file("word/document.xml", options).unwrap();
        zip_writer.write_all(document_xml.as_bytes()).unwrap();
        zip_writer.finish().unwrap().into_inner()
    }

    async fn register_docx_file(
        dir: &tempfile::TempDir,
        name: &str,
        bytes: &[u8],
    ) -> (Database, String, PathBuf) {
        let db_path = dir.path().join("test_docx.sqlite");
        let db = Database::connect(&db_path).await.unwrap();
        db.run_migrations().await.unwrap();

        let src_dir = dir.path().join("src");
        let originals_dir = dir.path().join("originals");
        std::fs::create_dir_all(&src_dir).unwrap();

        let file = src_dir.join(name);
        std::fs::write(&file, bytes).unwrap();

        let storage = FileStorageService::new(&originals_dir);
        let paths = vec![(file.clone(), "household_documents".to_string())];
        let report = register_files(db.pool(), &storage, &paths).await.unwrap();

        let registered = match &report.files[0] {
            RegistrationResult::Imported(f) | RegistrationResult::Duplicate(f) => f.clone(),
        };
        (db, registered.file_id, file)
    }

    #[tokio::test]
    async fn test_extract_docx_text() {
        let bytes = minimal_docx_bytes("Grandma's handwritten pie notes.");
        let text = extract_docx_text(&bytes).unwrap();
        assert_eq!(text, "Grandma's handwritten pie notes.");
    }

    #[tokio::test]
    async fn test_parse_docx_becomes_searchable() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_docx_file(
            &dir,
            "family-tree.docx",
            &minimal_docx_bytes("We are the Browns."),
        )
        .await;

        let doc = parse_docx_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap()
            .expect("Expected DOCX to be parsed");

        assert_eq!(doc.title, "family-tree");
        assert_eq!(doc.format, "docx");
        assert_eq!(doc.status, "indexed");
        assert!(doc.body.contains("Browns"));

        let row: (String, String) =
            sqlx::query_as("SELECT status, body FROM documents WHERE id = ?")
                .bind(&doc.id)
                .fetch_one(db.pool())
                .await
                .unwrap();
        assert_eq!(row.0, "indexed");
        assert!(row.1.contains("Browns"));

        let results = SearchIndex::search_fts(db.pool(), "Browns", None, 10)
            .await
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_id, doc.id);
    }

    #[tokio::test]
    async fn test_broken_docx_is_marked_needs_parser_upgrade() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) =
            register_docx_file(&dir, "scanned.docx", b"not a real docx").await;

        let doc = parse_docx_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap()
            .expect("Expected DOCX to be parsed");

        assert_eq!(doc.status, "needs_parser_upgrade");
        assert!(doc.body.is_empty());

        let row: (String,) = sqlx::query_as("SELECT status FROM documents WHERE id = ?")
            .bind(&doc.id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(row.0, "needs_parser_upgrade");

        let results = SearchIndex::search_fts(db.pool(), "real", None, 10)
            .await
            .unwrap();
        assert!(results.is_empty());
    }

    #[tokio::test]
    async fn test_parse_skips_non_docx_files() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_docx_file(&dir, "note.txt", b"hello world").await;

        let result = parse_docx_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_parse_docx_is_idempotent() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_docx_file(
            &dir,
            "letter.docx",
            &minimal_docx_bytes("A precious memory."),
        )
        .await;

        for _ in 0..2 {
            parse_docx_document(db.pool(), &file, &file_id, "household_documents")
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
}
