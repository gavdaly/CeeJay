use anyhow::{Context, Result};
use sqlx::{Pool, Sqlite};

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

    pub async fn delete_source(pool: &Pool<Sqlite>, source_type: &str, source_id: &str) -> Result<()> {
        sqlx::query("DELETE FROM search_index WHERE source_type = ? AND source_id = ?")
            .bind(source_type)
            .bind(source_id)
            .execute(pool)
            .await
            .context("Failed to delete source from FTS5 search_index")?;

        Ok(())
    }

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
            .bind(limit as i64)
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
            .bind(limit as i64)
            .fetch_all(pool)
            .await
        }
        .context("Failed to execute FTS5 search query")?;

        let results = rows
            .into_iter()
            .map(|(source_type, source_id, collection, title, snippet, rank)| SearchResultRow {
                source_type,
                source_id,
                collection,
                title,
                snippet,
                rank,
            })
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

        let db = Database::connect(&db_path).await.expect("Failed to connect");
        db.run_migrations().await.expect("Failed to run migrations");

        let sample_row = SearchIndexRow {
            source_type: "document".to_string(),
            source_id: "doc-123".to_string(),
            collection: "household_documents".to_string(),
            title: "Grandma's Favorite Apple Pie Recipe".to_string(),
            body: "Combine fresh honeycrisp apples with cinnamon, nutmeg, and brown sugar. Bake at 375 degrees.".to_string(),
        };

        SearchIndex::index_row(db.pool(), &sample_row).await.expect("Failed to index row");

        let results = SearchIndex::search_fts(db.pool(), "cinnamon honeycrisp", None, 10)
            .await
            .expect("Search query failed");

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source_id, "doc-123");
        assert_eq!(results[0].title, "Grandma's Favorite Apple Pie Recipe");
    }
}

