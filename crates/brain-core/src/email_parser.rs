use anyhow::{Context, Result};
use mail_parser::{Addr, Address, MessageParser, MimeHeaders, PartType};
use sqlx::{Pool, Sqlite};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::chunking::{
    chunk_text, delete_chunks_for_file, store_chunks, TextChunk, DEFAULT_CHUNK_OVERLAP,
    DEFAULT_CHUNK_SIZE,
};
use crate::duplicates::{find_existing_by_sha256, register_file};
use crate::hashing;
use crate::search_index::SearchIndex;
use crate::storage::FileStorageService;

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

#[derive(Debug, Clone)]
pub struct EmailAttachment {
    pub id: String,
    pub email_id: String,
    pub file_id: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub is_inline: bool,
    pub content_id: Option<String>,
}

/// True when the file extension marks an RFC822 email message.
#[must_use]
pub fn is_email_extension(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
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
        (Some(name), Some(address)) if name != address => format!("{name} <{address}>"),
        (Some(name), Some(_) | None) => name.to_string(),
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
///
/// # Errors
///
/// Returns an error if the email file cannot be read, the message cannot be
/// parsed, or the email row cannot be stored.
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
        .map(std::string::ToString::to_string)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "(no subject)".to_string());
    let sender = format_address_field(message.from());
    let recipients = format_address_field(message.to());
    let cc = format_address_field(message.cc());
    let date_sent = message
        .date()
        .map(mail_parser::DateTime::to_rfc3339)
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

/// Compose the searchable text for an email from its metadata and body. The
/// metadata block (subject, sender, recipients, date) is prepended so a keyword
/// search on any of those fields finds the email, and every chunk built from
/// this text carries citation context.
#[must_use]
pub fn compose_email_searchable_text(email: &EmailRecord) -> String {
    let mut text = format!(
        "Subject: {}\nFrom: {}\nTo: {}\nDate: {}",
        email.subject, email.sender, email.recipients, email.date_sent
    );
    if !email.cc.is_empty() {
        let _ = write!(text, "\nCc: {}", email.cc);
    }
    let body = email.body_text.trim();
    if !body.is_empty() {
        let _ = write!(text, "\n\n{body}");
    }
    text
}

/// Split an email's composed searchable text into chunks, store them in the
/// `chunks` table (`source_type = "email"`, `source_id` = email id, `title` =
/// subject) and index every chunk into the FTS5 `search_index` (as
/// `source_type = "chunk"`) so emails are keyword-searchable. Existing chunks
/// and FTS rows for the email's file are replaced first, keeping rescans
/// idempotent. Returns the stored chunks (empty when there is no text).
///
/// # Errors
///
/// Returns an error if chunking or any database operation fails.
pub async fn chunk_and_store_email(
    pool: &Pool<Sqlite>,
    email: &EmailRecord,
) -> Result<Vec<TextChunk>> {
    let searchable = compose_email_searchable_text(email);
    let bodies = chunk_text(&searchable, DEFAULT_CHUNK_SIZE, DEFAULT_CHUNK_OVERLAP);
    if bodies.is_empty() {
        return Ok(Vec::new());
    }

    let now = chrono::Utc::now().to_rfc3339();
    let records: Vec<TextChunk> = bodies
        .into_iter()
        .enumerate()
        .map(|(chunk_index, body)| TextChunk {
            id: Uuid::new_v4().to_string(),
            source_type: "email".to_string(),
            source_id: email.id.clone(),
            file_id: email.file_id.clone(),
            chunk_index,
            title: email.subject.clone(),
            body,
            collection: email.collection.clone(),
            created_at: now.clone(),
        })
        .collect();

    SearchIndex::delete_chunks_for_file(pool, &email.file_id).await?;
    delete_chunks_for_file(pool, &email.file_id).await?;
    store_chunks(pool, &records).await?;
    SearchIndex::index_chunks(pool, &records).await?;
    Ok(records)
}

/// Derive a file extension from a MIME content type, used when an attachment
/// part has no usable filename.
fn extension_for_content_type(content_type: &str) -> &'static str {
    match content_type
        .to_lowercase()
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
    {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/tiff" => "tif",
        "image/heic" | "image/heif" => "heic",
        "image/bmp" => "bmp",
        "application/pdf" => "pdf",
        "text/plain" => "txt",
        "text/html" => "html",
        "text/csv" => "csv",
        "application/json" => "json",
        "application/zip" => "zip",
        "text/vcard" => "vcf",
        "application/msword" => "doc",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => "docx",
        "message/rfc822" => "eml",
        _ => "bin",
    }
}

/// Pick a safe, extension-preserving filename for an attachment part so the
/// normal file classifier can label it (document/photo/...). Nameless text
/// parts are skipped (likely stray body parts); nameless binary parts are
/// preserved with a name derived from their content type so embedded photos
/// are never lost.
fn attachment_filename(part: &mail_parser::MessagePart<'_>) -> Option<PathBuf> {
    let name = part
        .attachment_name()
        .map(Path::new)
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|n| !n.trim().is_empty());

    let content_type = part
        .content_type()
        .map(|ct| match ct.subtype() {
            Some(subtype) => format!("{}/{}", ct.ctype().to_lowercase(), subtype.to_lowercase()),
            None => ct.ctype().to_lowercase(),
        })
        .unwrap_or_default();

    let mut name = if let Some(name) = name {
        name
    } else {
        if content_type.starts_with("text/") {
            return None;
        }
        "attachment".to_string()
    };

    let has_extension = Path::new(&name)
        .extension()
        .is_some_and(|ext| !ext.is_empty());
    if !has_extension {
        let derived = extension_for_content_type(&content_type);
        if derived != "bin" {
            name = format!("{name}.{derived}");
        }
    }

    Some(PathBuf::from(name))
}

/// Extract attachments from an `.eml` message into `originals`, register each
/// one as a `files` row with `source_type = email_attachment`, and link it to
/// the parent email row in `email_attachments`. Re-runs are idempotent: content
/// already registered by SHA-256 links to the existing file record instead of
/// being stored again, and the old links are removed with the previous email
/// row during parsing.
///
/// # Errors
///
/// Returns an error if the email cannot be read or parsed, an attachment
/// cannot be extracted or stored, or any database operation fails.
pub async fn extract_email_attachments(
    pool: &Pool<Sqlite>,
    storage: &FileStorageService,
    src_path: &Path,
    email_id: &str,
    collection: &str,
) -> Result<Vec<EmailAttachment>> {
    if !is_email_extension(src_path) {
        return Ok(Vec::new());
    }

    let raw = std::fs::read(src_path)
        .with_context(|| format!("Failed to read email file: {}", src_path.display()))?;

    let message = MessageParser::new()
        .with_minimal_headers()
        .parse(&raw)
        .context("Failed to parse email message")?;

    let mut extracted = Vec::new();

    for part in message.attachments() {
        let Some(name) = attachment_filename(part) else {
            continue;
        };
        let contents = part.contents();
        if contents.is_empty() {
            continue;
        }

        let temp_dir =
            tempfile::tempdir().context("Failed to create temporary directory for attachment")?;
        let temp_path = temp_dir.path().join(&name);
        std::fs::write(&temp_path, contents).with_context(|| {
            format!(
                "Failed to write attachment to temporary file: {}",
                temp_path.display()
            )
        })?;

        let sha256 = hashing::sha256_hex(&temp_path)?;
        let (file_id, mime_type, size_bytes) =
            if let Some(existing) = find_existing_by_sha256(pool, &sha256).await? {
                (existing.id, existing.mime_type, existing.size_bytes)
            } else {
                let stored = storage.store_original(&temp_path)?;
                let provenance = format!("{}#attachment:{}", src_path.display(), name.display());
                register_file(
                    pool,
                    &stored,
                    Path::new(&provenance),
                    collection,
                    &stored.mime_type,
                    &stored.file_kind,
                    "email_attachment",
                )
                .await?;
                let size_bytes = i64::try_from(stored.size_bytes)
                    .context("attachment size does not fit in i64")?;
                (stored.file_id, stored.mime_type, size_bytes)
            };

        let content_id = part.content_id().map(std::string::ToString::to_string);
        let is_inline = matches!(part.body, PartType::InlineBinary(_))
            || part
                .content_disposition()
                .is_some_and(mail_parser::ContentType::is_inline);

        let link_id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT INTO email_attachments
             (id, email_id, file_id, original_name, mime_type, size_bytes, is_inline, content_id, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&link_id)
        .bind(email_id)
        .bind(&file_id)
        .bind(name.to_string_lossy().to_string())
        .bind(&mime_type)
        .bind(size_bytes)
        .bind(i64::from(is_inline))
        .bind(&content_id)
        .bind(&now)
        .execute(pool)
        .await
        .context("Failed to insert email attachment link")?;

        extracted.push(EmailAttachment {
            id: link_id,
            email_id: email_id.to_string(),
            file_id,
            original_name: name.to_string_lossy().to_string(),
            mime_type,
            size_bytes,
            is_inline,
            content_id,
        });
    }

    Ok(extracted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{register_files, Database, FileStorageService, RegistrationResult};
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

    #[test]
    fn test_compose_email_searchable_text_includes_metadata_and_body() {
        let email = EmailRecord {
            id: "email-1".to_string(),
            file_id: "file-1".to_string(),
            subject: "Sunday Dinner".to_string(),
            sender: "Grandma O'Brien <grandma@example.com>".to_string(),
            recipients: "Family <family@example.com>".to_string(),
            cc: "Uncle Pat <pat@example.com>".to_string(),
            date_sent: "1974-08-12T10:30:00Z".to_string(),
            body_text: "Come over on Sunday, I'll make apple pie.".to_string(),
            body_html: String::new(),
            collection: "legacy_emails".to_string(),
        };

        let text = compose_email_searchable_text(&email);
        assert!(text.contains("Subject: Sunday Dinner"));
        assert!(text.contains("Grandma O'Brien <grandma@example.com>"));
        assert!(text.contains("Family <family@example.com>"));
        assert!(text.contains("Cc: Uncle Pat <pat@example.com>"));
        assert!(text.contains("1974-08-12T10:30:00Z"));
        assert!(text.contains("apple pie"));
    }

    #[tokio::test]
    async fn test_chunk_and_store_email_is_searchable() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_email_file(&dir, "sunday.eml", SAMPLE_EML).await;

        let email = parse_email_document(db.pool(), &file, &file_id, "legacy_emails")
            .await
            .unwrap()
            .unwrap();

        let stored = chunk_and_store_email(db.pool(), &email).await.unwrap();
        assert_eq!(stored.len(), 1);

        let row: (String, String, String, String, String) = sqlx::query_as(
            "SELECT source_type, source_id, file_id, title, collection
             FROM chunks WHERE file_id = ?",
        )
        .bind(&file_id)
        .fetch_one(db.pool())
        .await
        .unwrap();
        assert_eq!(row.0, "email");
        assert_eq!(row.1, email.id);
        assert_eq!(row.2, file_id);
        assert_eq!(row.3, "Sunday Dinner");
        assert_eq!(row.4, "legacy_emails");

        for query in ["Sunday", "Dinner", "apple", "Grandma"] {
            let results = crate::search_index::SearchIndex::search_fts(db.pool(), query, None, 10)
                .await
                .unwrap();
            assert!(
                results.iter().any(|r| r.title == "Sunday Dinner"),
                "expected an FTS hit for {query:?}, got {results:?}"
            );
        }
    }

    #[tokio::test]
    async fn test_chunk_and_store_email_is_idempotent() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_email_file(&dir, "sunday.eml", SAMPLE_EML).await;

        for _ in 0..2 {
            let email = parse_email_document(db.pool(), &file, &file_id, "legacy_emails")
                .await
                .unwrap()
                .unwrap();
            chunk_and_store_email(db.pool(), &email).await.unwrap();
        }

        let chunk_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM chunks WHERE file_id = ?")
            .bind(&file_id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(chunk_count, 1);

        let fts_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM search_index WHERE source_type = 'chunk'
             AND source_id IN (SELECT id FROM chunks WHERE file_id = ?)",
        )
        .bind(&file_id)
        .fetch_one(db.pool())
        .await
        .unwrap();
        assert_eq!(fts_count, 1);
    }

    #[tokio::test]
    async fn test_chunk_and_store_email_splits_long_body() {
        let dir = tempdir().unwrap();
        let paragraph = "Grandma wrote a very long letter about growing up in Galway. ";
        let long_eml = format!(
            "From: Grandma <grandma@example.com>\nTo: Family <family@example.com>\n\
             Date: Mon, 12 Aug 1974 10:30:00 +0000\nSubject: The Long Letter\n\n{}",
            paragraph.repeat(400)
        );
        let (db, file_id, file) = register_email_file(&dir, "long.eml", &long_eml).await;

        let email = parse_email_document(db.pool(), &file, &file_id, "legacy_emails")
            .await
            .unwrap()
            .unwrap();

        let stored = chunk_and_store_email(db.pool(), &email).await.unwrap();
        assert!(stored.len() >= 2);

        let indexed: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM search_index WHERE source_type = 'chunk'
             AND source_id IN (SELECT id FROM chunks WHERE file_id = ?)",
        )
        .bind(&file_id)
        .fetch_one(db.pool())
        .await
        .unwrap();
        assert_eq!(indexed, i64::try_from(stored.len()).unwrap());
    }

    const ATTACHMENT_EML: &str = "\
From: Grandma O'Brien <grandma@example.com>
To: Family <family@example.com>
Date: Mon, 12 Aug 1974 10:30:00 +0000
Subject: Holiday photos
MIME-Version: 1.0
Content-Type: multipart/mixed; boundary=\"MIX\"

--MIX
Content-Type: text/plain; charset=UTF-8

See attached.
--MIX
Content-Type: image/jpeg; name=\"beach.jpg\"
Content-Disposition: attachment; filename=\"beach.jpg\"
Content-Transfer-Encoding: base64

ZmFrZWpwZWdieXRlczEyMw==
--MIX
Content-Type: application/pdf; name=\"receipt.pdf\"
Content-Disposition: attachment; filename=\"receipt.pdf\"
Content-Transfer-Encoding: base64

JVBERi0xLjQgZmFrZSByZWNlaXB0IGJ5dGVz
--MIX
Content-Type: image/jpeg
Content-Disposition: inline
Content-Transfer-Encoding: base64
Content-ID: <photo1>

aW5saW5lLXBob3RvLWJ5dGVz
--MIX--
";

    #[tokio::test]
    async fn test_extract_email_attachments_stores_and_links() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_email_file(&dir, "photos.eml", ATTACHMENT_EML).await;

        let email = parse_email_document(db.pool(), &file, &file_id, "legacy_emails")
            .await
            .unwrap()
            .unwrap();

        let storage = FileStorageService::new(dir.path().join("originals"));
        let attachments =
            extract_email_attachments(db.pool(), &storage, &file, &email.id, "legacy_emails")
                .await
                .unwrap();

        assert_eq!(attachments.len(), 3);

        let beach = attachments
            .iter()
            .find(|a| a.original_name == "beach.jpg")
            .expect("beach.jpg attachment");
        assert!(!beach.is_inline);
        assert_eq!(beach.email_id, email.id);
        assert_eq!(beach.mime_type, "image/jpeg");

        let receipt = attachments
            .iter()
            .find(|a| a.original_name == "receipt.pdf")
            .expect("receipt.pdf attachment");
        assert_eq!(receipt.mime_type, "application/pdf");

        let inline = attachments
            .iter()
            .find(|a| a.is_inline)
            .expect("inline image attachment");
        assert_eq!(inline.content_id.as_deref(), Some("photo1"));

        let links: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM email_attachments WHERE email_id = ?")
                .bind(&email.id)
                .fetch_one(db.pool())
                .await
                .unwrap();
        assert_eq!(links, 3);

        let source_types: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT source_type FROM files WHERE source_type IS NOT NULL",
        )
        .fetch_all(db.pool())
        .await
        .unwrap();
        assert!(
            source_types.contains(&"email_attachment".to_string()),
            "attachments registered with source_type email_attachment: {source_types:?}"
        );

        for attachment in &attachments {
            let (kind, stored): (String, String) =
                sqlx::query_as("SELECT file_kind, stored_path FROM files WHERE id = ?")
                    .bind(&attachment.file_id)
                    .fetch_one(db.pool())
                    .await
                    .unwrap();
            assert!(
                std::path::Path::new(&stored).exists(),
                "stored original exists"
            );
            match attachment.original_name.as_str() {
                "beach.jpg" | "attachment.jpg" => assert_eq!(kind, "photo"),
                "receipt.pdf" => assert_eq!(kind, "document"),
                _ => panic!("unexpected attachment {}", attachment.original_name),
            }
        }
    }

    #[tokio::test]
    async fn test_extract_email_attachments_is_idempotent() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_email_file(&dir, "photos.eml", ATTACHMENT_EML).await;

        let storage = FileStorageService::new(dir.path().join("originals"));

        let first_email = parse_email_document(db.pool(), &file, &file_id, "legacy_emails")
            .await
            .unwrap()
            .unwrap();
        let first =
            extract_email_attachments(db.pool(), &storage, &file, &first_email.id, "legacy_emails")
                .await
                .unwrap();
        assert_eq!(first.len(), 3);

        let files_before: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM files WHERE source_type = 'email_attachment'")
                .fetch_one(db.pool())
                .await
                .unwrap();
        assert_eq!(files_before, 3);

        let second_email = parse_email_document(db.pool(), &file, &file_id, "legacy_emails")
            .await
            .unwrap()
            .unwrap();
        let second = extract_email_attachments(
            db.pool(),
            &storage,
            &file,
            &second_email.id,
            "legacy_emails",
        )
        .await
        .unwrap();
        assert_eq!(second.len(), 3);

        let files_after: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM files WHERE source_type = 'email_attachment'")
                .fetch_one(db.pool())
                .await
                .unwrap();
        assert_eq!(
            files_after, files_before,
            "no duplicate file rows on rescan"
        );

        let links: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM email_attachments WHERE email_id = ?")
                .bind(&second_email.id)
                .fetch_one(db.pool())
                .await
                .unwrap();
        assert_eq!(links, 3);
    }
}
