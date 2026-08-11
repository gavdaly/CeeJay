use anyhow::{Context, Result};
use mail_parser::{Addr, Address, MessageParser};
use sqlx::{Pool, Sqlite};
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct EmailRecord {
    pub id: String,
    pub file_id: String,
    pub subject: String,
    pub sender: String,
    pub recipients: String,
    pub cc: String,
    pub date_sent: String,
    pub body_text: String,
    pub body_html: String,
    pub collection: String,
}

/// True when the file extension marks an RFC822 email message.
pub fn is_email_extension(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_lowercase())
            .as_deref(),
        Some("eml")
    )
}

/// Render one address as `Name <email>` when both are present, otherwise the
/// part that exists.
fn format_addr(addr: &Addr) -> String {
    let name = addr.name().map(str::trim).filter(|n| !n.is_empty());
    let address = addr.address().map(str::trim).filter(|a| !a.is_empty());
    match (name, address) {
        (Some(name), Some(address)) if name != address => format!("{} <{}>", name, address),
        (Some(name), Some(_)) | (Some(name), None) => name.to_string(),
        (None, Some(address)) => address.to_string(),
        (None, None) => String::new(),
    }
}

/// Render an address header (`From`, `To`, `Cc`) as a comma-separated string.
/// Groups are flattened into their member addresses.
fn format_address_field(address: Option<&Address>) -> String {
    let Some(address) = address else {
        return String::new();
    };
    address
        .iter()
        .map(format_addr)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Parse an `.eml` file into the `emails` table. Returns `Ok(None)` when the
/// file is not an email so callers can skip it. Re-parsing the same `file_id`
/// replaces the previous email row, keeping scans idempotent.
pub async fn parse_email_document(
    pool: &Pool<Sqlite>,
    src_path: &Path,
    file_id: &str,
    collection: &str,
) -> Result<Option<EmailRecord>> {
    if !is_email_extension(src_path) {
        return Ok(None);
    }

    let raw = std::fs::read(src_path)
        .with_context(|| format!("Failed to read email file: {}", src_path.display()))?;

    let message = MessageParser::new()
        .with_minimal_headers()
        .parse(&raw)
        .context("Failed to parse email message")?;

    let subject = message
        .subject()
        .map(|s| s.to_string())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "(no subject)".to_string());
    let sender = format_address_field(message.from());
    let recipients = format_address_field(message.to());
    let cc = format_address_field(message.cc());
    let date_sent = message
        .date()
        .map(|date| date.to_rfc3339())
        .unwrap_or_default();
    let body_text = message
        .body_text(0)
        .map(|body| body.to_string())
        .unwrap_or_default();
    let body_html = message
        .body_html(0)
        .map(|body| body.to_string())
        .unwrap_or_default();

    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query("DELETE FROM emails WHERE file_id = ?")
        .bind(file_id)
        .execute(pool)
        .await
        .context("Failed to remove previous email row")?;

    sqlx::query(
        "INSERT INTO emails (id, file_id, subject, sender, recipients, cc, date_sent,
                            body_text, body_html, collection, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(file_id)
    .bind(&subject)
    .bind(&sender)
    .bind(&recipients)
    .bind(&cc)
    .bind(&date_sent)
    .bind(&body_text)
    .bind(&body_html)
    .bind(collection)
    .bind(&now)
    .execute(pool)
    .await
    .context("Failed to insert email into emails table")?;

    Ok(Some(EmailRecord {
        id,
        file_id: file_id.to_string(),
        subject,
        sender,
        recipients,
        cc,
        date_sent,
        body_text,
        body_html,
        collection: collection.to_string(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Database, FileStorageService, RegistrationResult, register_files};
    use std::path::PathBuf;
    use tempfile::tempdir;

    const SAMPLE_EML: &str = "\
From: Grandma O'Brien <grandma@example.com>
To: Family <family@example.com>
Cc: Uncle Pat <pat@example.com>
Date: Mon, 12 Aug 1974 10:30:00 +0000
Subject: Sunday Dinner
MIME-Version: 1.0
Content-Type: text/plain; charset=UTF-8

Come over on Sunday, I'll make apple pie and a pot of tea.
";

    async fn register_email_file(
        dir: &tempfile::TempDir,
        name: &str,
        content: &str,
    ) -> (Database, String, PathBuf) {
        let db_path = dir.path().join("test_email.sqlite");
        let db = Database::connect(&db_path).await.unwrap();
        db.run_migrations().await.unwrap();

        let src_dir = dir.path().join("src");
        let originals_dir = dir.path().join("originals");
        std::fs::create_dir_all(&src_dir).unwrap();

        let file = src_dir.join(name);
        std::fs::write(&file, content).unwrap();

        let storage = FileStorageService::new(&originals_dir);
        let paths = vec![(file.clone(), "legacy_emails".to_string())];
        let report = register_files(db.pool(), &storage, &paths).await.unwrap();

        let registered = match &report.files[0] {
            RegistrationResult::Imported(f) | RegistrationResult::Duplicate(f) => f.clone(),
        };
        (db, registered.file_id, file)
    }

    #[tokio::test]
    async fn test_parse_email_extracts_fields() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_email_file(&dir, "sunday.eml", SAMPLE_EML).await;

        let email = parse_email_document(db.pool(), &file, &file_id, "legacy_emails")
            .await
            .unwrap()
            .expect("Expected email to be parsed");

        assert_eq!(email.subject, "Sunday Dinner");
        assert_eq!(email.sender, "Grandma O'Brien <grandma@example.com>");
        assert_eq!(email.recipients, "Family <family@example.com>");
        assert_eq!(email.cc, "Uncle Pat <pat@example.com>");
        assert_eq!(email.date_sent, "1974-08-12T10:30:00Z");
        assert!(email.body_text.contains("apple pie"));
    }

    #[tokio::test]
    async fn test_parse_email_stores_row() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_email_file(&dir, "sunday.eml", SAMPLE_EML).await;

        let email = parse_email_document(db.pool(), &file, &file_id, "legacy_emails")
            .await
            .unwrap()
            .unwrap();

        let row: (String, String, String) =
            sqlx::query_as("SELECT subject, sender, collection FROM emails WHERE id = ?")
                .bind(&email.id)
                .fetch_one(db.pool())
                .await
                .unwrap();
        assert_eq!(row.0, "Sunday Dinner");
        assert_eq!(row.1, "Grandma O'Brien <grandma@example.com>");
        assert_eq!(row.2, "legacy_emails");
    }

    #[tokio::test]
    async fn test_parse_email_is_idempotent() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_email_file(&dir, "sunday.eml", SAMPLE_EML).await;

        for _ in 0..2 {
            parse_email_document(db.pool(), &file, &file_id, "legacy_emails")
                .await
                .unwrap()
                .unwrap();
        }

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM emails WHERE file_id = ?")
            .bind(&file_id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(count, 1);
    }

    #[tokio::test]
    async fn test_parse_email_handles_missing_subject() {
        let dir = tempdir().unwrap();
        let raw = "From: a@example.com\nTo: b@example.com\n\nJust a body.\n";
        let (db, file_id, file) = register_email_file(&dir, "nosubject.eml", raw).await;

        let email = parse_email_document(db.pool(), &file, &file_id, "legacy_emails")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(email.subject, "(no subject)");
    }

    #[tokio::test]
    async fn test_parse_email_skips_non_eml() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_email_file(&dir, "note.txt", "not an email").await;

        let result = parse_email_document(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap();
        assert!(result.is_none());
    }
}
