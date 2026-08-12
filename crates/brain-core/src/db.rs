use anyhow::{Context, Result};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Pool, Sqlite};
use std::fs;
use std::path::Path;
use std::str::FromStr;

#[derive(Clone, Debug)]
pub struct Database {
    pool: Pool<Sqlite>,
}

impl Database {
    /// Open (creating if needed) the `SQLite` database at `db_path`.
    ///
    /// # Errors
    ///
    /// Returns an error if the parent directory cannot be created, the database
    /// URL is invalid, or the connection pool cannot be established.
    pub async fn connect<P: AsRef<Path>>(db_path: P) -> Result<Self> {
        let db_path = db_path.as_ref();

        if let Some(parent) = db_path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!(
                    "Failed to create parent directory for SQLite DB: {}",
                    parent.display()
                )
            })?;
        }

        let db_url = format!("sqlite://{}", db_path.to_string_lossy());
        let options = SqliteConnectOptions::from_str(&db_url)?.create_if_missing(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .with_context(|| {
                format!(
                    "Failed to connect to SQLite database at {}",
                    db_path.display()
                )
            })?;

        Ok(Self { pool })
    }

    #[must_use]
    pub fn pool(&self) -> &Pool<Sqlite> {
        &self.pool
    }

    /// Run all bundled SQL migrations against the database.
    ///
    /// # Errors
    ///
    /// Returns an error if any migration fails to execute.
    pub async fn run_migrations(&self) -> Result<()> {
        let initial_migration = include_str!("../../../migrations/001_initial.sql");
        sqlx::raw_sql(initial_migration)
            .execute(&self.pool)
            .await
            .context("Failed to execute 001_initial.sql migration")?;

        let fts5_migration = include_str!("../../../migrations/002_fts5.sql");
        sqlx::raw_sql(fts5_migration)
            .execute(&self.pool)
            .await
            .context("Failed to execute 002_fts5.sql migration")?;

        let attachments_migration = include_str!("../../../migrations/003_email_attachments.sql");
        sqlx::raw_sql(attachments_migration)
            .execute(&self.pool)
            .await
            .context("Failed to execute 003_email_attachments.sql migration")?;

        // SQLite has no `ADD COLUMN IF NOT EXISTS`; guard the column add so
        // re-runs on existing databases stay idempotent.
        let columns: Vec<String> =
            sqlx::query_scalar("SELECT name FROM pragma_table_info('files')")
                .fetch_all(&self.pool)
                .await
                .context("Failed to inspect files table columns")?;
        if !columns.iter().any(|col| col == "source_type") {
            sqlx::raw_sql("ALTER TABLE files ADD COLUMN source_type TEXT NOT NULL DEFAULT 'inbox'")
                .execute(&self.pool)
                .await
                .context("Failed to add source_type column to files table")?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_database_connection_and_initial_migration() {
        let dir = tempdir().unwrap();
        let db_path = dir.path().join("test_brain.sqlite");

        let db = Database::connect(&db_path)
            .await
            .expect("Failed to connect");
        db.run_migrations()
            .await
            .expect("Failed to run 001_initial.sql migration");

        assert!(db_path.exists());

        // Verify table existence in sqlite_master
        let tables: Vec<String> = sqlx::query_scalar(
            "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'",
        )
        .fetch_all(db.pool())
        .await
        .expect("Failed to query tables");

        let expected_tables = vec![
            "files",
            "documents",
            "emails",
            "photos",
            "contacts",
            "receipts",
            "chunks",
            "chat_messages",
            "email_attachments",
        ];

        for expected in expected_tables {
            assert!(
                tables.contains(&expected.to_string()),
                "Expected table '{expected}' to exist, found: {tables:?}"
            );
        }

        // 003 adds a source_type column to files (guarded, idempotent on re-run).
        db.run_migrations()
            .await
            .expect("Failed to re-run migrations");
        let columns: Vec<String> =
            sqlx::query_scalar("SELECT name FROM pragma_table_info('files')")
                .fetch_all(db.pool())
                .await
                .unwrap();
        assert!(
            columns.contains(&"source_type".to_string()),
            "Expected files.source_type to exist, found: {columns:?}"
        );
    }
}
