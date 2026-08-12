use anyhow::{Context, Result};
use sqlx::{Pool, Sqlite};

use crate::chunking::TextChunk;

#[derive(Debug, Clone, PartialEq)]
pub struct SearchIndexRow {
    pub source_type: String,
    pub source_id: String,
    pub collection: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SearchResultRow {
    pub source_type: String,
    pub source_id: String,
    pub collection: String,
    pub title: String,
    pub snippet: String,
    pub rank: f64,
}

pub struct SearchIndex;

impl SearchIndex {
    /// Replace any existing FTS row for the source with `row`, keeping the
    /// index in sync with re-parsed sources.
    ///
    /// # Errors
    ///
    /// Returns an error if the delete or insert query fails.
    pub async fn index_row(pool: &Pool<Sqlite>, row: &SearchIndexRow) -> Result<()> {
        Self::delete_source(pool, &row.source_type, &row.source_id).await?;

        sqlx::query(
            "INSERT INTO search_index (source_type, source_id, collection, title, body)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&row.source_type)
        .bind(&row.source_id)
        .bind(&row.collection)
        .bind(&row.title)
        .bind(&row.body)
        .execute(pool)
        .await
        .context("Failed to insert row into FTS5 search_index")?;

        Ok(())
    }

    /// Delete all FTS rows for a given source.
    ///
    /// # Errors
    ///
    /// Returns an error if the delete query fails.
    pub async fn delete_source(
        pool: &Pool<Sqlite>,
        source_type: &str,
        source_id: &str,
    ) -> Result<()> {
        sqlx::query("DELETE FROM search_index WHERE source_type = ? AND source_id = ?")
            .bind(source_type)
            .bind(source_id)
            .execute(pool)
            .await
            .context("Failed to delete source from FTS5 search_index")?;

        Ok(())
    }

    /// Delete the FTS rows for every chunk belonging to `file_id`. Chunk ids
    /// are regenerated on every re-chunk, so this runs before re-chunking to
    /// avoid stale entries accumulating in `search_index`.
    ///
    /// # Errors
    ///
    /// Returns an error if the delete query fails.
    pub async fn delete_chunks_for_file(pool: &Pool<Sqlite>, file_id: &str) -> Result<()> {
        sqlx::query(
            "DELETE FROM search_index WHERE source_type = 'chunk'
             AND source_id IN (SELECT id FROM chunks WHERE file_id = ?)",
        )
        .bind(file_id)
        .execute(pool)
        .await
        .context("Failed to delete chunk rows from FTS5 search_index")?;

        Ok(())
    }

    /// Delete the FTS rows for every chunk belonging to a given source, e.g. a
    /// contact whose id changes on re-parse. Unlike `delete_chunks_for_file`
    /// this is per-source, so re-chunking one of several sources that share a
    /// `file_id` (multiple contacts in one `.vcf`) never removes siblings'
    /// rows.
    ///
    /// # Errors
    ///
    /// Returns an error if the delete query fails.
    pub async fn delete_chunks_for_source(
        pool: &Pool<Sqlite>,
        source_type: &str,
        source_id: &str,
    ) -> Result<()> {
        sqlx::query(
            "DELETE FROM search_index WHERE source_type = 'chunk'
             AND source_id IN (SELECT id FROM chunks WHERE source_type = ? AND source_id = ?)",
        )
        .bind(source_type)
        .bind(source_id)
        .execute(pool)
        .await
        .context("Failed to delete source chunk rows from FTS5 search_index")?;

        Ok(())
    }

    /// Insert one FTS row per chunk so chunks are keyword-searchable. The chunk
    /// carries its own `source_type = "chunk"` and `source_id` (its chunk id),
    /// along with the document title and collection.
    ///
    /// # Errors
    ///
    /// Returns an error if any chunk fails to be indexed.
    pub async fn index_chunks(pool: &Pool<Sqlite>, chunks: &[TextChunk]) -> Result<()> {
        for chunk in chunks {
            Self::index_row(
                pool,
                &SearchIndexRow {
                    source_type: "chunk".to_string(),
                    source_id: chunk.id.clone(),
                    collection: chunk.collection.clone(),
                    title: chunk.title.clone(),
                    body: chunk.body.clone(),
                },
            )
            .await
            .with_context(|| format!("Failed to index chunk {}", chunk.id))?;
        }
        Ok(())
    }

    /// Run a keyword search over the FTS5 index. When `collection_filter` is
    /// `Some`, results are restricted to that collection. Returns at most
    /// `limit` results ordered by rank.
    ///
    /// # Errors
    ///
    /// Returns an error if the FTS5 query fails.
    pub async fn search_fts(
        pool: &Pool<Sqlite>,
        query_text: &str,
        collection_filter: Option<&str>,
        limit: usize,
    ) -> Result<Vec<SearchResultRow>> {
        let clean_query = query_text.trim();
        if clean_query.is_empty() {
            return Ok(Vec::new());
        }
        let limit = i64::try_from(limit).context("search limit does not fit in i64")?;

        let fts_query = clean_query
            .split_whitespace()
            .map(|term| format!("\"{}\"", term.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" AND ");

        let rows = if let Some(collection) = collection_filter {

            sqlx::query_as::<_, (String, String, String, String, String, f64)>(
                "SELECT source_type, source_id, collection, title, snippet(search_index, 4, '<b>', '</b>', '...', 32) as snippet, rank
                 FROM search_index
                 WHERE search_index MATCH ? AND collection = ?
                 ORDER BY rank LIMIT ?",
            )
            .bind(&fts_query)
            .bind(collection)
            .bind(limit)
            .fetch_all(pool)
            .await
        } else {
            sqlx::query_as::<_, (String, String, String, String, String, f64)>(
                "SELECT source_type, source_id, collection, title, snippet(search_index, 4, '<b>', '</b>', '...', 32) as snippet, rank
                 FROM search_index
                 WHERE search_index MATCH ?
                 ORDER BY rank LIMIT ?",
            )
            .bind(&fts_query)
            .bind(limit)
            .fetch_all(pool)
            .await
        }
        .context("Failed to execute FTS5 search query")?;

        let results = rows
            .into_iter()
            .map(
                |(source_type, source_id, collection, title, snippet, rank)| SearchResultRow {
                    source_type,
                    source_id,
                    collection,
                    title,
                    snippet,
                    rank,
                },
            )
            .collect();

        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Database;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_fts5_insert_and_search() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test_fts5.sqlite");

        let db = Database::connect(&db_path)
            .await
            .expect("Failed to connect");
        db.run_migrations().await.expect("Failed to run migrations");

        let sample_row = SearchIndexRow {
            source_type: "document".to_string(),
            source_id: "doc-123".to_string(),
            collection: "household_documents".to_string(),
            title: "Grandma's Favorite Apple Pie Recipe".to_string(),
            body: "Combine fresh honeycrisp apples with cinnamon, nutmeg, and brown sugar. Bake at 375 degrees.".to_string(),
        };

        SearchIndex::index_row(db.pool(), &sample_row)
            .await
            .expect("Failed to index row");

        let results = SearchIndex::search_fts(db.pool(), "cinnamon honeycrisp", None, 10)
            .await
            .expect("Search query failed");

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_id, "doc-123");
        assert_eq!(results[0].title, "Grandma's Favorite Apple Pie Recipe");
    }
}
