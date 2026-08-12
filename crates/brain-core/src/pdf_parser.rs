use anyhow::{Context, Result};
use sqlx::{Pool, Sqlite};
use std::path::Path;
use uuid::Uuid;

use crate::search_index::{SearchIndex, SearchIndexRow};
use crate::text_parser::{title_from_filename, DocumentRecord};

/// True when the file extension marks a PDF document.
#[must_use]
pub fn is_pdf_extension(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
            .as_deref(),
        Some("pdf")
    )
}

/// Extract readable text from a PDF. Returns an empty string when no text can
/// be extracted (for example a scanned, image-only PDF).
///
/// # Errors
///
/// Returns an error if the PDF text layer cannot be extracted.
pub fn extract_pdf_text(bytes: &[u8]) -> Result<String> {
    let text =
        pdf_extract::extract_text_from_mem(bytes).with_context(|| "PDF text extraction failed")?;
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

/// Parse a PDF into the `documents` table. When the text layer extracts
/// cleanly the document is stored with status `indexed` and indexed into FTS5.
/// When extraction fails or yields no text the document is still recorded with
/// status `needs_ocr` (partial metadata only) so ingestion never blocks on a
/// scanned or broken PDF. Returns `Ok(None)` for files that are not PDFs.
///
/// # Errors
///
/// Returns an error if the PDF cannot be read or the document cannot be stored
/// or indexed.
pub async fn parse_pdf_document(
    pool: &Pool<Sqlite>,
    src_path: &Path,
    file_id: &str,
    collection: &str,
) -> Result<Option<DocumentRecord>> {
    if !is_pdf_extension(src_path) {
        return Ok(None);
    }

    let bytes = std::fs::read(src_path)
        .with_context(|| format!("Failed to read PDF file: {}", src_path.display()))?;

    let extracted = match extract_pdf_text(&bytes) {
        Ok(text) => text,
        Err(err) => {
            tracing::warn!(path = %src_path.display(), error = %err, "PDF extraction failed");
            String::new()
        }
    };

    let title = title_from_filename(src_path);
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    remove_existing_document(pool, file_id).await?;

    let status = if extracted.is_empty() {
        tracing::warn!(path = %src_path.display(), "PDF has no extractable text; marking needs_ocr");
        "needs_ocr".to_string()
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
    .bind("pdf")
    .bind(collection)
    .bind(&status)
    .bind(&now)
    .execute(pool)
    .await
    .context("Failed to insert PDF into documents table")?;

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
        .with_context(|| format!("Failed to index PDF {}", src_path.display()))?;
    }

    Ok(Some(DocumentRecord {
        id,
        file_id: file_id.to_string(),
        title,
        body: extracted,
        format: "pdf".to_string(),
        collection: collection.to_string(),
        status,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::search_index::SearchIndex;
    use crate::{register_files, Database, FileStorageService};
    use std::path::PathBuf;
    use tempfile::tempdir;

    /// Build a minimal but valid single-page PDF containing `text`.
    fn minimal_pdf_bytes(text: &str) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"%PDF-1.4\n");

        let o1 = out.len();
        out.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");

        let o2 = out.len();
        out.extend_from_slice(b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n");

        let o3 = out.len();
        out.extend_from_slice(
            b"3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
              /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>\nendobj\n",
        );

        let content = format!("BT /F1 24 Tf 72 720 Td ({text}) Tj ET\n");
        let o4 = out.len();
        out.extend_from_slice(
            format!(
                "4 0 obj\n<< /Length {} >>\nstream\n{}endstream\nendobj\n",
                content.len(),
                content
            )
            .as_bytes(),
        );

        let o5 = out.len();
        out.extend_from_slice(
            b"5 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n",
        );

        let xref_offset = out.len();
        out.extend_from_slice(b"xref\n0 6\n0000000000 65535 f \n");
        for offset in [o1, o2, o3, o4, o5] {
            out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(b"trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n");
        out.extend_from_slice(format!("{xref_offset}\n%%EOF\n").as_bytes());
        out
    }

    async fn register_file(
        dir: &tempfile::TempDir,
        name: &str,
        bytes: &[u8],
    ) -> (Database, String, PathBuf) {
        let db_path = dir.path().join("test_pdf.sqlite");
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
            crate::RegistrationResult::Imported(f) | crate::RegistrationResult::Duplicate(f) => {
                f.clone()
            }
        };
        (db, registered.file_id, file)
    }

    #[tokio::test]
    async fn test_parse_text_pdf_becomes_searchable() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_file(
            &dir,
            "grandma-recipes.pdf",
            &minimal_pdf_bytes("Grandma baked apple pies every Sunday."),
        )
        .await;

        let doc = parse_pdf_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap()
            .expect("Expected PDF to be parsed");

        assert_eq!(doc.title, "grandma-recipes");
        assert_eq!(doc.format, "pdf");
        assert_eq!(doc.status, "indexed");
        assert!(doc.body.contains("Grandma"));

        let row: (String, String) =
            sqlx::query_as("SELECT status, body FROM documents WHERE id = ?")
                .bind(&doc.id)
                .fetch_one(db.pool())
                .await
                .unwrap();
        assert_eq!(row.0, "indexed");
        assert!(row.1.contains("apple pies"));

        let results = SearchIndex::search_fts(db.pool(), "Grandma", None, 10)
            .await
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_id, doc.id);
    }

    #[tokio::test]
    async fn test_broken_pdf_is_marked_needs_ocr() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) =
            register_file(&dir, "scanned.pdf", b"this is not a real pdf").await;

        let doc = parse_pdf_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap()
            .expect("Expected PDF to be parsed");

        assert_eq!(doc.status, "needs_ocr");
        assert!(doc.body.is_empty());

        let row: (String,) = sqlx::query_as("SELECT status FROM documents WHERE id = ?")
            .bind(&doc.id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(row.0, "needs_ocr");

        let results = SearchIndex::search_fts(db.pool(), "real", None, 10)
            .await
            .unwrap();
        assert!(results.is_empty());
    }

    #[tokio::test]
    async fn test_parse_skips_non_pdf_files() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_file(&dir, "note.txt", b"hello world").await;

        let result = parse_pdf_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_parse_pdf_is_idempotent() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_file(
            &dir,
            "letter.pdf",
            &minimal_pdf_bytes("A precious memory, written down."),
        )
        .await;

        for _ in 0..2 {
            parse_pdf_document(db.pool(), &file, &file_id, "household_documents")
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
