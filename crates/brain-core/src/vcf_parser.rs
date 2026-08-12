use anyhow::{Context, Result};
use sqlx::{Pool, Sqlite};
use std::fmt::Write as _;
use std::path::Path;
use uuid::Uuid;

use crate::chunking::{
    chunk_text, delete_chunks_for_file, delete_source_chunks, store_chunks, TextChunk,
    DEFAULT_CHUNK_OVERLAP, DEFAULT_CHUNK_SIZE,
};
use crate::search_index::SearchIndex;

/// A contact parsed from a `.vcf` file and stored in the `contacts` table.
#[derive(Debug, Clone)]
pub struct ContactRecord {
    pub id: String,
    pub file_id: String,
    pub name: String,
    pub phones: Vec<String>,
    pub emails: Vec<String>,
    pub organization: Option<String>,
    pub notes: Option<String>,
    pub collection: String,
    pub status: String,
}

/// True when the file extension marks a vCard contact file.
#[must_use]
pub fn is_vcf_extension(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
            .as_deref(),
        Some("vcf" | "vcard")
    )
}

/// Unfold folded vCard lines (continuations start with a space or tab) and
/// split the file into one list of property lines per `BEGIN:VCARD`..`END`.
fn split_vcards(raw: &str) -> Vec<Vec<String>> {
    let mut cards: Vec<Vec<String>> = Vec::new();
    let mut current: Option<Vec<String>> = None;
    let mut in_vcard = false;

    for raw_line in raw.split('\n') {
        let line = raw_line.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with("BEGIN:VCARD") {
            in_vcard = true;
            current = Some(Vec::new());
            continue;
        }
        if trimmed.starts_with("END:VCARD") {
            if let Some(card) = current.take() {
                cards.push(card);
            }
            in_vcard = false;
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(card) = current.as_mut() {
                if let Some(last) = card.last_mut() {
                    if last.ends_with('=') {
                        last.pop();
                    }
                    last.push_str(line.trim_start());
                }
            }
            continue;
        }
        if in_vcard {
            if let Some(card) = current.as_mut() {
                card.push(line.to_string());
            }
        }
    }

    cards
}

/// Decode vCard 2.1 `ENCODING=QUOTED-PRINTABLE` values: `=XX` hex escapes are
/// turned into bytes and soft line breaks (`=` at end of line) vanish. Bytes are
/// interpreted as UTF-8, falling back to Latin-1 when that fails (older vCard
/// exports often encode e.g. `=FC` as a single Latin-1 byte).
fn quoted_printable_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'='
            && i + 2 < bytes.len()
            && bytes[i + 1].is_ascii_hexdigit()
            && bytes[i + 2].is_ascii_hexdigit()
        {
            let hi = u8::try_from((bytes[i + 1] as char).to_digit(16).unwrap()).unwrap_or(0);
            let lo = u8::try_from((bytes[i + 2] as char).to_digit(16).unwrap()).unwrap_or(0);
            out.push(hi * 16 + lo);
            i += 3;
        } else if bytes[i] == b'=' && (i + 1 >= bytes.len() || bytes[i + 1] == b'\n') {
            i += 1;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    match String::from_utf8(out) {
        Ok(text) => text,
        Err(err) => err.into_bytes().iter().map(|&b| b as char).collect(),
    }
}

/// Undo vCard backslash escaping (`\,` `\;` `\:` `\n` `\\`) in a property value.
fn unescape_vcard(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.peek().copied() {
                Some('n' | 'N') => {
                    out.push('\n');
                    chars.next();
                }
                Some(next @ ('\\' | ';' | ':' | ',')) => {
                    out.push(next);
                    chars.next();
                }
                Some(next) => {
                    out.push('\\');
                    out.push(next);
                    chars.next();
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Split a property line into `(name, params, value)`. The name may carry a
/// vCard 4.0 group prefix (`item1.EMAIL`); params sit between the first `;`
/// and the first `:`; the value is everything after the first `:`.
fn parse_property_line(line: &str) -> Option<(String, String, String)> {
    let colon = line.find(':')?;
    let header = &line[..colon];
    let value = &line[colon + 1..];
    let (name, params) = match header.find(';') {
        Some(i) => (&header[..i], &header[i + 1..]),
        None => (header, ""),
    };
    let params_upper = params.to_uppercase();
    let is_qp =
        params_upper.contains("ENCODING=QUOTED-PRINTABLE") || params_upper.contains("ENCODING=Q");
    let value = if is_qp {
        quoted_printable_decode(value)
    } else {
        value.to_string()
    };
    Some((name.to_uppercase(), params.to_string(), value))
}

/// Strip a vCard 4.0 group prefix (`item1.EMAIL` -> `EMAIL`).
fn property_key(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) => &name[i + 1..],
        None => name,
    }
}

fn build_name_from_n(n_value: &str) -> Option<String> {
    let parts: Vec<&str> = n_value.split(';').map(str::trim).collect();
    let last = parts.first().copied().unwrap_or("");
    let first = parts.get(1).copied().unwrap_or("");
    let mut name = String::new();
    if !first.is_empty() {
        name.push_str(first);
    }
    if !first.is_empty() && !last.is_empty() {
        name.push(' ');
    }
    if !last.is_empty() {
        name.push_str(last);
    }
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

fn push_unique(list: &mut Vec<String>, value: &str) {
    let value = value.trim();
    if value.is_empty() {
        return;
    }
    if !list
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(value))
    {
        list.push(value.to_string());
    }
}

/// Fields extracted from one vCard entry: name, emails, phones, organization,
/// and notes (in that order).
type VCardFields = (
    Option<String>,
    Vec<String>,
    Vec<String>,
    Option<String>,
    Option<String>,
);

/// Extract the fields this block cares about from one vCard entry.
fn parse_vcard(card: &[String]) -> VCardFields {
    let mut fn_name: Option<String> = None;
    let mut n_value: Option<String> = None;
    let mut emails: Vec<String> = Vec::new();
    let mut phones: Vec<String> = Vec::new();
    let mut org: Option<String> = None;
    let mut note: Option<String> = None;

    for line in card {
        let Some((name, _params, raw_value)) = parse_property_line(line) else {
            continue;
        };
        let value = unescape_vcard(&raw_value);
        match property_key(&name) {
            "FN" => {
                if fn_name.is_none() {
                    fn_name = Some(value);
                }
            }
            "N" => {
                if n_value.is_none() {
                    n_value = Some(value);
                }
            }
            "EMAIL" => push_unique(&mut emails, &value),
            "TEL" => push_unique(&mut phones, &value),
            "ORG" => {
                if org.is_none() {
                    org = value
                        .split(';')
                        .next()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(String::from);
                }
            }
            "NOTE" if note.is_none() => {
                note = Some(value);
            }
            _ => {}
        }
    }

    let name = fn_name
        .filter(|n| !n.trim().is_empty())
        .or_else(|| n_value.as_deref().and_then(build_name_from_n))
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty());

    (name, emails, phones, org, note)
}

/// Parse a `.vcf` file into `contacts` table rows. Returns `Ok(None)` when the
/// file is not a vCard so callers can skip it. Every `BEGIN:VCARD` entry is
/// imported (name + emails + phones + organization + notes); entries with no
/// recognizable fields and files with no parseable vCards fall back to a single
/// row holding the raw VCF text with `status = "needs_parser_upgrade"` so
/// ingestion never blocks. Re-parsing the same `file_id` replaces previous
/// contact rows, keeping scans idempotent.
///
/// # Errors
///
/// Returns an error if the vCard file cannot be read or any contact row cannot
/// be stored.
pub async fn parse_vcf_contacts(
    pool: &Pool<Sqlite>,
    src_path: &Path,
    file_id: &str,
    collection: &str,
) -> Result<Option<Vec<ContactRecord>>> {
    if !is_vcf_extension(src_path) {
        return Ok(None);
    }

    let raw = std::fs::read_to_string(src_path)
        .with_context(|| format!("Failed to read vCard file: {}", src_path.display()))?;
    let cards = split_vcards(&raw);

    sqlx::query("DELETE FROM contacts WHERE file_id = ?")
        .bind(file_id)
        .execute(pool)
        .await
        .context("Failed to remove previous contact rows")?;

    // Contact ids are regenerated on every parse, so the previous parse's
    // chunks (which reference the old contact ids) are cleaned up per file,
    // keeping rescans idempotent.
    SearchIndex::delete_chunks_for_file(pool, file_id).await?;
    delete_chunks_for_file(pool, file_id).await?;

    let mut records = Vec::new();
    let mut parsed_any = false;

    for card in &cards {
        let (name, emails, phones, org, note) = parse_vcard(card);
        let Some(name) = name.filter(|n| !n.is_empty()) else {
            continue;
        };
        parsed_any = true;
        records.push(
            insert_contact(
                pool,
                file_id,
                collection,
                &NewContact {
                    name: &name,
                    phones: &phones,
                    emails: &emails,
                    org: org.as_deref(),
                    notes: note.as_deref(),
                },
                "indexed",
            )
            .await?,
        );
    }

    if !parsed_any {
        let fallback_name = src_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("(unknown contact)");
        records.push(
            insert_contact(
                pool,
                file_id,
                collection,
                &NewContact {
                    name: fallback_name,
                    phones: &[],
                    emails: &[],
                    org: None,
                    notes: Some(&raw),
                },
                "needs_parser_upgrade",
            )
            .await?,
        );
    }

    Ok(Some(records))
}

/// Fields for inserting a new contact row.
struct NewContact<'a> {
    name: &'a str,
    phones: &'a [String],
    emails: &'a [String],
    org: Option<&'a str>,
    notes: Option<&'a str>,
}

async fn insert_contact(
    pool: &Pool<Sqlite>,
    file_id: &str,
    collection: &str,
    contact: &NewContact<'_>,
    status: &str,
) -> Result<ContactRecord> {
    let id = Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let phones_json =
        serde_json::to_string(contact.phones).context("Failed to serialize contact phones")?;
    let emails_json =
        serde_json::to_string(contact.emails).context("Failed to serialize contact emails")?;

    sqlx::query(
        "INSERT INTO contacts
         (id, file_id, name, phones_json, emails_json, organization, notes, collection, status, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(file_id)
    .bind(contact.name)
    .bind(&phones_json)
    .bind(&emails_json)
    .bind(contact.org)
    .bind(contact.notes)
    .bind(collection)
    .bind(status)
    .bind(&now)
    .execute(pool)
    .await
    .context("Failed to insert contact into contacts table")?;

    Ok(ContactRecord {
        id,
        file_id: file_id.to_string(),
        name: contact.name.to_string(),
        phones: contact.phones.to_vec(),
        emails: contact.emails.to_vec(),
        organization: contact.org.map(String::from),
        notes: contact.notes.map(String::from),
        collection: collection.to_string(),
        status: status.to_string(),
    })
}

/// Compose the searchable text for a contact from its fields. The metadata
/// block (name, phones, emails, organization, notes) is prepended so a keyword
/// search on any of those fields finds the contact, and every chunk built from
/// this text carries citation context.
#[must_use]
pub fn compose_contact_searchable_text(contact: &ContactRecord) -> String {
    let mut text = format!(
        "Name: {}\nPhone: {}\nEmail: {}",
        contact.name,
        contact.phones.join(", "),
        contact.emails.join(", ")
    );
    if let Some(org) = contact
        .organization
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        let _ = write!(text, "\nOrganization: {org}");
    }
    if let Some(notes) = contact.notes.as_deref().filter(|s| !s.trim().is_empty()) {
        let _ = write!(text, "\nNotes: {notes}");
    }
    text
}

/// Split a contact's composed searchable text into chunks, store them in the
/// `chunks` table (`source_type = "contact"`, `source_id` = contact id, `title`
/// = contact name, `file_id` preserved so the source file can be traced) and
/// index every chunk into the FTS5 `search_index` (as `source_type = "chunk"`)
/// so contacts are keyword-searchable by name, phone, or email. Existing chunks
/// and FTS rows for this contact are replaced first, keeping rescans idempotent
/// even when several contacts share one source file. Returns the stored chunks
/// (empty when there is no text).
///
/// # Errors
///
/// Returns an error if chunking or any database operation fails.
pub async fn chunk_and_store_contact(
    pool: &Pool<Sqlite>,
    contact: &ContactRecord,
) -> Result<Vec<TextChunk>> {
    let searchable = compose_contact_searchable_text(contact);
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
            source_type: "contact".to_string(),
            source_id: contact.id.clone(),
            file_id: contact.file_id.clone(),
            chunk_index,
            title: contact.name.clone(),
            body,
            collection: contact.collection.clone(),
            created_at: now.clone(),
        })
        .collect();

    SearchIndex::delete_chunks_for_source(pool, "contact", &contact.id).await?;
    delete_source_chunks(pool, "contact", &contact.id).await?;
    store_chunks(pool, &records).await?;
    SearchIndex::index_chunks(pool, &records).await?;
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{register_files, Database};
    use std::path::PathBuf;
    use tempfile::tempdir;

    const SAMPLE_VCF: &str = "\
BEGIN:VCARD
VERSION:3.0
N:O'Brien;Mary;;;
FN:Mary O'Brien
TEL;TYPE=HOME,VOICE:+1 555-0101
TEL;TYPE=CELL,VOICE:+1 555-0102
EMAIL;TYPE=INTERNET:mary.obrien@example.com
ORG:Family
NOTE:Granny's sister in Galway.
END:VCARD
BEGIN:VCARD
VERSION:2.1
N;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:D=FCbbers;Uwe;;;
FN;CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE:Uwe D=FCbbers
TEL;TYPE=CELL:555-0200
EMAIL:uwe@example.com
END:VCARD
";

    async fn register_contact_file(
        dir: &tempfile::TempDir,
        name: &str,
        content: &str,
    ) -> (Database, String, PathBuf) {
        let db_path = dir.path().join("test_contacts.sqlite");
        let db = Database::connect(&db_path).await.unwrap();
        db.run_migrations().await.unwrap();

        let src_dir = dir.path().join("src");
        let originals_dir = dir.path().join("originals");
        std::fs::create_dir_all(&src_dir).unwrap();

        let file = src_dir.join(name);
        std::fs::write(&file, content).unwrap();

        let storage = crate::FileStorageService::new(&originals_dir);
        let paths = vec![(file.clone(), "legacy_contacts".to_string())];
        let report = register_files(db.pool(), &storage, &paths).await.unwrap();

        let registered = match &report.files[0] {
            crate::RegistrationResult::Imported(f) | crate::RegistrationResult::Duplicate(f) => {
                f.clone()
            }
        };
        (db, registered.file_id, file)
    }

    #[test]
    fn test_is_vcf_extension() {
        assert!(is_vcf_extension(Path::new("contacts.vcf")));
        assert!(is_vcf_extension(Path::new("card.VCARD")));
        assert!(!is_vcf_extension(Path::new("note.txt")));
    }

    #[test]
    fn test_split_vcards_and_unfold() {
        let raw = "BEGIN:VCARD\r\nFN:Mary O'Brie\r\n n, the Younger\r\nEND:VCARD\r\n";
        let cards = split_vcards(raw);
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0], vec!["FN:Mary O'Brien, the Younger"]);
    }

    #[test]
    fn test_quoted_printable_decode() {
        assert_eq!(quoted_printable_decode("D=FCbbers"), "Dübbers");
        assert_eq!(quoted_printable_decode("=C3=A9=2C=20caf=C3=A9"), "é, café");
        assert_eq!(quoted_printable_decode("plain text"), "plain text");
    }

    #[test]
    fn test_parse_vcard_extracts_fields() {
        let cards = split_vcards(SAMPLE_VCF);
        let (name, emails, phones, org, note) = parse_vcard(&cards[0]);
        assert_eq!(name.as_deref(), Some("Mary O'Brien"));
        assert_eq!(emails, vec!["mary.obrien@example.com"]);
        assert_eq!(phones, vec!["+1 555-0101", "+1 555-0102"]);
        assert_eq!(org.as_deref(), Some("Family"));
        assert_eq!(note.as_deref(), Some("Granny's sister in Galway."));
    }

    #[test]
    fn test_parse_vcard_decodes_quoted_printable() {
        let cards = split_vcards(SAMPLE_VCF);
        let (name, emails, phones, org, _) = parse_vcard(&cards[1]);
        assert_eq!(name.as_deref(), Some("Uwe Dübbers"));
        assert_eq!(emails, vec!["uwe@example.com"]);
        assert_eq!(phones, vec!["555-0200"]);
        assert_eq!(org, None);
    }

    #[test]
    fn test_build_name_from_n() {
        assert_eq!(
            build_name_from_n("O'Brien;Mary;;;").as_deref(),
            Some("Mary O'Brien")
        );
        assert_eq!(build_name_from_n(";;;"), None);
    }

    #[tokio::test]
    async fn test_parse_vcf_contacts_stores_rows() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_contact_file(&dir, "family.vcf", SAMPLE_VCF).await;

        let contacts = parse_vcf_contacts(db.pool(), &file, &file_id, "legacy_contacts")
            .await
            .unwrap()
            .expect("Expected contacts to be parsed");

        assert_eq!(contacts.len(), 2);

        let mary = contacts.iter().find(|c| c.name == "Mary O'Brien").unwrap();
        assert_eq!(mary.status, "indexed");
        assert_eq!(mary.collection, "legacy_contacts");
        assert_eq!(mary.phones, vec!["+1 555-0101", "+1 555-0102"]);
        assert_eq!(mary.organization.as_deref(), Some("Family"));

        let uwe = contacts.iter().find(|c| c.name == "Uwe Dübbers").unwrap();
        assert_eq!(uwe.emails, vec!["uwe@example.com"]);

        let row: (String, String) =
            sqlx::query_as("SELECT phones_json, emails_json FROM contacts WHERE id = ?")
                .bind(&mary.id)
                .fetch_one(db.pool())
                .await
                .unwrap();
        let phones: Vec<String> = serde_json::from_str(&row.0).unwrap();
        let emails: Vec<String> = serde_json::from_str(&row.1).unwrap();
        assert_eq!(phones.len(), 2);
        assert_eq!(emails.len(), 1);
    }

    #[tokio::test]
    async fn test_parse_vcf_contacts_is_idempotent() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_contact_file(&dir, "family.vcf", SAMPLE_VCF).await;

        for _ in 0..2 {
            let contacts = parse_vcf_contacts(db.pool(), &file, &file_id, "legacy_contacts")
                .await
                .unwrap()
                .unwrap();
            assert_eq!(contacts.len(), 2);
        }

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM contacts WHERE file_id = ?")
            .bind(&file_id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(count, 2);
    }

    #[tokio::test]
    async fn test_parse_vcf_contacts_falls_back_for_unparseable_file() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) =
            register_contact_file(&dir, "broken.vcf", "BEGIN:VCARD\nNOPE\n").await;

        let contacts = parse_vcf_contacts(db.pool(), &file, &file_id, "legacy_contacts")
            .await
            .unwrap()
            .expect("Expected fallback contact");

        assert_eq!(contacts.len(), 1);
        assert_eq!(contacts[0].status, "needs_parser_upgrade");
        assert!(contacts[0]
            .notes
            .as_deref()
            .unwrap_or("")
            .contains("BEGIN:VCARD"));
    }

    #[tokio::test]
    async fn test_parse_vcf_contacts_skips_non_vcf() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_contact_file(&dir, "note.txt", "not a vcard").await;

        let result = parse_vcf_contacts(db.pool(), &file, &file_id, "household_documents")
            .await
            .unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_compose_contact_searchable_text_includes_fields() {
        let contact = ContactRecord {
            id: "contact-1".to_string(),
            file_id: "file-1".to_string(),
            name: "Mary O'Brien".to_string(),
            phones: vec!["+1 555-0101".to_string(), "+1 555-0102".to_string()],
            emails: vec!["mary.obrien@example.com".to_string()],
            organization: Some("Family".to_string()),
            notes: Some("Granny's sister in Galway.".to_string()),
            collection: "legacy_contacts".to_string(),
            status: "indexed".to_string(),
        };

        let text = compose_contact_searchable_text(&contact);
        assert!(text.contains("Name: Mary O'Brien"));
        assert!(text.contains("+1 555-0101"));
        assert!(text.contains("+1 555-0102"));
        assert!(text.contains("mary.obrien@example.com"));
        assert!(text.contains("Organization: Family"));
        assert!(text.contains("Granny's sister in Galway."));
    }

    async fn parse_and_chunk_all(db: &Database, file_id: &str, file: &Path) -> usize {
        let contacts = parse_vcf_contacts(db.pool(), file, file_id, "legacy_contacts")
            .await
            .unwrap()
            .unwrap();
        let mut total = 0;
        for contact in &contacts {
            let stored = chunk_and_store_contact(db.pool(), contact).await.unwrap();
            total += stored.len();
        }
        total
    }

    #[tokio::test]
    async fn test_chunk_and_store_contact_is_searchable() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_contact_file(&dir, "family.vcf", SAMPLE_VCF).await;

        let contacts = parse_vcf_contacts(db.pool(), &file, &file_id, "legacy_contacts")
            .await
            .unwrap()
            .unwrap();
        let mary = contacts.iter().find(|c| c.name == "Mary O'Brien").unwrap();

        let stored = chunk_and_store_contact(db.pool(), mary).await.unwrap();
        assert_eq!(stored.len(), 1);

        let row: (String, String, String, String, String, String) = sqlx::query_as(
            "SELECT source_type, source_id, file_id, title, collection, body
             FROM chunks WHERE source_id = ?",
        )
        .bind(&mary.id)
        .fetch_one(db.pool())
        .await
        .unwrap();
        assert_eq!(row.0, "contact");
        assert_eq!(row.1, mary.id);
        assert_eq!(row.2, file_id);
        assert_eq!(row.3, "Mary O'Brien");
        assert_eq!(row.4, "legacy_contacts");
        assert!(row.5.contains("Name: Mary O'Brien"));

        for query in ["O'Brien", "555-0102", "mary.obrien@example.com", "Galway"] {
            let results = crate::search_index::SearchIndex::search_fts(db.pool(), query, None, 10)
                .await
                .unwrap();
            assert!(
                results.iter().any(|r| r.title == "Mary O'Brien"),
                "expected an FTS hit for {query:?}, got {results:?}"
            );
        }
    }

    #[tokio::test]
    async fn test_chunk_and_store_contact_is_idempotent_with_shared_file() {
        let dir = tempdir().unwrap();
        let (db, file_id, file) = register_contact_file(&dir, "family.vcf", SAMPLE_VCF).await;

        let first = parse_and_chunk_all(&db, &file_id, &file).await;
        assert_eq!(first, 2, "one chunk per contact");

        parse_and_chunk_all(&db, &file_id, &file).await;

        let chunk_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM chunks WHERE file_id = ?")
            .bind(&file_id)
            .fetch_one(db.pool())
            .await
            .unwrap();
        assert_eq!(chunk_count, 2, "one chunk per contact, no growth on rescan");

        let fts_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM search_index WHERE source_type = 'chunk'
             AND source_id IN (SELECT id FROM chunks WHERE file_id = ?)",
        )
        .bind(&file_id)
        .fetch_one(db.pool())
        .await
        .unwrap();
        assert_eq!(fts_count, 2, "FTS rows stay in sync with chunk rows");

        for name in ["Mary O'Brien", "Uwe Dübbers"] {
            let fts_for: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM search_index WHERE source_type = 'chunk'
                 AND source_id IN (SELECT id FROM chunks WHERE title = ?)",
            )
            .bind(name)
            .fetch_one(db.pool())
            .await
            .unwrap();
            assert_eq!(fts_for, 1, "no orphan FTS rows for contact {name}");
        }
    }
}
