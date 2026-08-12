use anyhow::{Context, Result};
use sqlx::{Pool, Sqlite};
use uuid::Uuid;

use crate::search_index::SearchIndex;
use crate::text_parser::DocumentRecord;

/// MVP target size for a single chunk in characters (~700 tokens).
pub const DEFAULT_CHUNK_SIZE: usize = 2500;

/// Overlap between adjacent chunks in characters, so words on a chunk boundary
/// are not lost when the chunk is embedded or searched.
pub const DEFAULT_CHUNK_OVERLAP: usize = 100;

/// A single embeddable unit of text with its source metadata preserved.
#[derive(Debug, Clone, PartialEq)]
pub struct TextChunk {
    pub id: String,
    pub source_type: String,
    pub source_id: String,
    pub file_id: String,
    pub chunk_index: usize,
    pub title: String,
    pub body: String,
    pub collection: String,
    pub created_at: String,
}

/// Split `text` into overlapping chunks. Each chunk targets `chunk_size`
/// characters and overlaps the previous chunk by `overlap` characters. Chunk
/// boundaries prefer paragraph/line breaks so chunks start and end on clean
/// boundaries when possible. Returns an empty vector for blank input.
#[must_use]
pub fn chunk_text(text: &str, chunk_size: usize, overlap: usize) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return Vec::new();
    }

    let mut chunks = Vec::new();
    let mut start = 0usize;

    while start < chars.len() {
        let window_end = (start + chunk_size).min(chars.len());
        let mut end = window_end;

        if window_end < chars.len() {
            let break_at = chars[start..window_end]
                .iter()
                .rposition(|c| *c == '\n')
                .or_else(|| {
                    chars[start..window_end]
                        .iter()
                        .rposition(|c| c.is_whitespace())
                })
                .filter(|pos| start + pos + 1 > start + overlap)
                .map(|pos| start + pos + 1);
            if let Some(candidate) = break_at {
                end = candidate;
            }
        }

        let chunk: String = chars[start..end].iter().collect();
        let trimmed = chunk.trim();
        if !trimmed.is_empty() {
            chunks.push(trimmed.to_string());
        }

        if end >= chars.len() {
            break;
        }
        start = end.saturating_sub(overlap);
    }

    chunks
}

/// Remove every stored chunk that references `file_id`, keeping re-ingestion
/// idempotent.
///
/// # Errors
///
/// Returns an error if the `SQLite` delete query fails.
pub async fn delete_chunks_for_file(pool: &Pool<Sqlite>, file_id: &str) -> Result<()> {
    sqlx::query("DELETE FROM chunks WHERE file_id = ?")
        .bind(file_id)
        .execute(pool)
        .await
        .context("Failed to delete chunks for file")?;
    Ok(())
}

/// Remove every stored chunk that references a source, e.g. a re-parsed
/// document whose ID changed.
///
/// # Errors
///
/// Returns an error if the `SQLite` delete query fails.
pub async fn delete_source_chunks(
    pool: &Pool<Sqlite>,
    source_type: &str,
    source_id: &str,
) -> Result<()> {
    sqlx::query("DELETE FROM chunks WHERE source_type = ? AND source_id = ?")
        .bind(source_type)
        .bind(source_id)
        .execute(pool)
        .await
        .context("Failed to delete chunks for source")?;
    Ok(())
}

/// Persist `chunks` into the `chunks` table.
///
/// # Errors
///
/// Returns an error if any insert query fails.
pub async fn store_chunks(pool: &Pool<Sqlite>, chunks: &[TextChunk]) -> Result<()> {
    for chunk in chunks {
        let chunk_index =
            i64::try_from(chunk.chunk_index).context("chunk index does not fit in i64")?;
        sqlx::query(
            "INSERT INTO chunks
                (id, source_type, source_id, file_id, chunk_index, title, body, collection, is_embedded, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0, ?)",
        )
        .bind(&chunk.id)
        .bind(&chunk.source_type)
        .bind(&chunk.source_id)
        .bind(&chunk.file_id)
        .bind(chunk_index)
        .bind(&chunk.title)
        .bind(&chunk.body)
        .bind(&chunk.collection)
        .bind(&chunk.created_at)
        .execute(pool)
        .await
        .with_context(|| format!("Failed to insert chunk {}", chunk.id))?;
    }
    Ok(())
}

/// Split a parsed document's body into chunks and store them in the `chunks`
/// table, preserving the document's source metadata on every chunk. Every chunk
/// is also indexed into the FTS5 `search_index` (as `source_type = "chunk"`)
/// so chunk text is keyword-searchable. Existing chunks and their FTS rows for
/// the file are replaced first, keeping rescans idempotent. Once a document's
/// full body lives in indexed chunks, its redundant whole-document FTS row is
/// removed so a keyword search returns exactly one entry per occurrence.
/// Returns the stored chunks (empty when the document has no text).
///
/// # Errors
///
/// Returns an error if chunking or any database operation fails.
pub async fn chunk_and_store_document(
    pool: &Pool<Sqlite>,
    doc: &DocumentRecord,
) -> Result<Vec<TextChunk>> {
    let bodies = chunk_text(&doc.body, DEFAULT_CHUNK_SIZE, DEFAULT_CHUNK_OVERLAP);
    if bodies.is_empty() {
        return Ok(Vec::new());
    }

    let now = chrono::Utc::now().to_rfc3339();
    let records: Vec<TextChunk> = bodies
        .into_iter()
        .enumerate()
        .map(|(chunk_index, body)| TextChunk {
            id: Uuid::new_v4().to_string(),
            source_type: "document".to_string(),
            source_id: doc.id.clone(),
            file_id: doc.file_id.clone(),
            chunk_index,
            title: doc.title.clone(),
            body,
            collection: doc.collection.clone(),
            created_at: now.clone(),
        })
        .collect();

    SearchIndex::delete_chunks_for_file(pool, &doc.file_id).await?;
    delete_chunks_for_file(pool, &doc.file_id).await?;
    store_chunks(pool, &records).await?;
    SearchIndex::index_chunks(pool, &records).await?;
    SearchIndex::delete_source(pool, "document", &doc.id).await?;
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{register_files, Database, FileStorageService, RegistrationResult};
    use std::fmt::Write as _;
    use std::path::PathBuf;
    use tempfile::tempdir;

    #[test]
    fn test_chunk_text_blank_input_returns_empty() {
        assert!(chunk_text("", DEFAULT_CHUNK_SIZE, DEFAULT_CHUNK_OVERLAP).is_empty());
        assert!(chunk_text("   \n \t ", DEFAULT_CHUNK_SIZE, DEFAULT_CHUNK_OVERLAP).is_empty());
    }

    #[test]
    fn test_chunk_text_short_text_single_chunk() {
        let chunks = chunk_text(
            "Grandma baked apple pies.",
            DEFAULT_CHUNK_SIZE,
            DEFAULT_CHUNK_OVERLAP,
        );
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0], "Grandma baked apple pies.");
    }

    #[test]
    fn test_chunk_text_long_text_produces_multiple_chunks() {
        let paragraph = "This is a sentence from Grandma's memoirs about growing up in Galway. ";
        let chunks = chunk_text(
            &paragraph.repeat(200),
            DEFAULT_CHUNK_SIZE,
            DEFAULT_CHUNK_OVERLAP,
        );
        assert!(chunks.len() >= 2);
        for chunk in &chunks {
            assert!(!chunk.is_empty());
            assert!(chunk.len() <= DEFAULT_CHUNK_SIZE);
        }
    }

    #[test]
    fn test_chunk_text_overlap_keeps_boundary_words() {
        let chunks = chunk_text(
            &"word ".repeat(3000),
            DEFAULT_CHUNK_SIZE,
            DEFAULT_CHUNK_OVERLAP,
        );
        assert!(chunks.len() >= 2);

        let first_tail: String = chunks[0]
            .chars()
            .rev()
            .take(50)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        assert!(chunks[1].contains(&first_tail));
    }

    #[test]
    fn test_chunk_text_breaks_on_paragraph_boundaries() {
        let mut body = String::new();
        for i in 0..100 {
            let _ = writeln!(
                body,
                "Paragraph {i} with some filler words here to give it length. "
            );
        }
        let chunks = chunk_text(&body, DEFAULT_CHUNK_SIZE, DEFAULT_CHUNK_OVERLAP);
        assert!(chunks.len() >= 2);
        for chunk in &chunks {
            assert!(chunk.ends_with("give it length."));
        }
    }

    async fn register_long_text_file(
        dir: &tempfile::TempDir,
        content: &str,
    ) -> (Database, String, PathBuf) {
        let db_path = dir.path().join("test_chunks.sqlite");
        let db = Database::connect(&db_path).await.unwrap();
        db.run_migrations().await.unwrap();

        let src_dir = dir.path().join("src");
        let originals_dir = dir.path().join("originals");
        std::fs::create_dir_all(&src_dir).unwrap();

        let file = src_dir.join("memoirs.txt");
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
    async fn test_chunk_and_store_document_produces_multiple_records() {
        let dir = tempdir().unwrap();
        let paragraph = "Grandma's memoirs: growing up in Galway with six sisters and a bakery. ";
        let (db, file_id, file) = register_long_text_file(&dir, &paragraph.repeat(300)).await;

        let doc = crate::text_parser::parse_text_document(
            db.pool(),
            &file,
            &file_id,
            "household_documents",
        )
        .await
        .unwrap()
        .expect("Expected document to be parsed");

        let stored = chunk_and_store_document(db.pool(), &doc).await.unwrap();
        assert!(stored.len() >= 2);

        let rows: Vec<(String, String, String, String, i64, String)> = sqlx::query_as(
            "SELECT source_type, source_id, file_id, title, chunk_index, collection
             FROM chunks WHERE file_id = ? ORDER BY chunk_index",
        )
        .bind(&file_id)
        .fetch_all(db.pool())
        .await
        .unwrap();

        assert_eq!(rows.len(), stored.len());
        for (row, expected) in rows.iter().zip(stored.iter()) {
            assert_eq!(row.0, "document");
            assert_eq!(row.1, doc.id);
            assert_eq!(row.2, file_id);
            assert_eq!(row.3, "memoirs");
            assert_eq!(row.4, i64::try_from(expected.chunk_index).unwrap());
            assert_eq!(row.5, "household_documents");
        }
    }

    #[tokio::test]
    async fn test_chunk_and_store_document_is_idempotent() {
        let dir = tempdir().unwrap();
        let paragraph = "A long family story repeated many times over for chunking. ";
        let (db, file_id, file) = register_long_text_file(&dir, &paragraph.repeat(300)).await;

        let doc = crate::text_parser::parse_text_document(
            db.pool(),
            &file,
            &file_id,
            "household_documents",
        )
        .await
        .unwrap()
        .unwrap();

        let stored_len = chunk_and_store_document(db.pool(), &doc)
            .await
            .unwrap()
            .len();
        assert!(stored_len >= 2);

        chunk_and_store_document(db.pool(), &doc).await.unwrap();

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM chunks WHERE file_id = ?")
            .bind(&file_id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(count, i64::try_from(stored_len).unwrap());
    }

    #[tokio::test]
    async fn test_chunk_and_store_skips_empty_document() {
        let dir = tempdir().unwrap();
        let paragraph = "A long family story repeated many times over for chunking. ";
        let (db, file_id, file) = register_long_text_file(&dir, &paragraph.repeat(300)).await;

        let doc = crate::text_parser::parse_text_document(
            db.pool(),
            &file,
            &file_id,
            "household_documents",
        )
        .await
        .unwrap()
        .unwrap();

        let empty = DocumentRecord {
            body: String::new(),
            ..doc
        };
        let stored = chunk_and_store_document(db.pool(), &empty).await.unwrap();
        assert!(stored.is_empty());
    }

    #[tokio::test]
    async fn test_chunks_are_keyword_searchable() {
        let dir = tempdir().unwrap();
        let paragraph =
            "Grandma's memoirs about growing up in Galway with six sisters and a bakery. ";
        let (db, file_id, file) = register_long_text_file(&dir, &paragraph.repeat(300)).await;

        let doc = crate::text_parser::parse_text_document(
            db.pool(),
            &file,
            &file_id,
            "household_documents",
        )
        .await
        .unwrap()
        .unwrap();

        let stored = chunk_and_store_document(db.pool(), &doc).await.unwrap();
        assert!(stored.len() >= 2);

        let results = crate::search_index::SearchIndex::search_fts(db.pool(), "Galway", None, 100)
            .await
            .unwrap();

        assert!(!results.is_empty());
        assert_eq!(
            results.iter().filter(|r| r.source_type == "chunk").count(),
            results.len()
        );
        for result in &results {
            assert_eq!(result.collection, "household_documents");
            assert_eq!(result.title, "memoirs");
        }
    }

    #[tokio::test]
    async fn test_rechunk_keeps_fts_rows_in_sync() {
        let dir = tempdir().unwrap();
        let paragraph = "A long family story repeated many times over for chunking. ";
        let (db, file_id, file) = register_long_text_file(&dir, &paragraph.repeat(300)).await;

        let doc = crate::text_parser::parse_text_document(
            db.pool(),
            &file,
            &file_id,
            "household_documents",
        )
        .await
        .unwrap()
        .unwrap();

        let first = chunk_and_store_document(db.pool(), &doc).await.unwrap();
        assert!(first.len() >= 2);

        let second = chunk_and_store_document(db.pool(), &doc).await.unwrap();

        let fts_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM search_index WHERE source_type = 'chunk'
             AND source_id IN (SELECT id FROM chunks WHERE file_id = ?)",
        )
        .bind(&file_id)
        .fetch_one(db.pool())
        .await
        .unwrap();

        assert_eq!(fts_count, i64::try_from(second.len()).unwrap());
        assert!(fts_count >= 2);
    }

    #[tokio::test]
    async fn test_chunking_removes_whole_document_fts_row() {
        let dir = tempdir().unwrap();
        let paragraph = "A long family story repeated many times over for chunking. ";
        let (db, file_id, file) = register_long_text_file(&dir, &paragraph.repeat(300)).await;

        let doc = crate::text_parser::parse_text_document(
            db.pool(),
            &file,
            &file_id,
            "household_documents",
        )
        .await
        .unwrap()
        .unwrap();

        let doc_rows: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM search_index WHERE source_type = 'document'")
                .fetch_one(db.pool())
                .await
                .unwrap();
        assert_eq!(doc_rows, 1);

        chunk_and_store_document(db.pool(), &doc).await.unwrap();

        let doc_rows_after: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM search_index WHERE source_type = 'document' AND source_id = ?",
        )
        .bind(&doc.id)
        .fetch_one(db.pool())
        .await
        .unwrap();
        assert_eq!(doc_rows_after, 0);
    }
}
