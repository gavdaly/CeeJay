use anyhow::{Context, Result};
use brain_core::{
    chunk_and_store_contact, chunk_and_store_document, chunk_and_store_email,
    extract_email_attachments, infer_collection, is_csv_extension, is_docx_extension,
    is_email_extension, is_json_extension, is_pdf_extension, is_vcf_extension, parse_docx_document,
    parse_email_document, parse_pdf_document, parse_structured_document, parse_text_document,
    parse_vcf_contacts, register_files, walk_inbox, Config, Database, FileStorageService,
    IngestionReport,
};
use clap::{Parser, Subcommand};
use notify::event::ModifyKind;
use notify::{
    Config as NotifyConfig, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(name = "brain-ingest", version, about = "Family Brain ingestion tool")]
struct Cli {
    /// Path to the configuration file (defaults to config/default.toml)
    #[arg(short, long)]
    config: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Scan the inbox directory and register new files
    Scan {
        /// List candidate files without registering them
        #[arg(long)]
        dry_run: bool,
    },

    /// Watch the inbox directory and ingest new files as they appear
    Watch {
        /// Seconds to wait after a change before ingesting, so file writes finish
        #[arg(long, default_value_t = 5)]
        cooldown_seconds: u64,

        /// Seconds between safety-net rescans (covers missed filesystem events)
        #[arg(long, default_value_t = 30)]
        poll_seconds: u64,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let cli = Cli::parse();

    let config = match &cli.config {
        Some(path) => Config::load_from_file(path)?,
        None => Config::load_default()?,
    };

    match cli.command {
        Commands::Scan { dry_run } => cmd_scan(&config, dry_run).await,
        Commands::Watch {
            cooldown_seconds,
            poll_seconds,
        } => cmd_watch(&config, cooldown_seconds, poll_seconds).await,
    }
}

/// Continuously ingest files dropped into the inbox. Runs an initial scan, then
/// reacts to filesystem change events (waiting a cooldown so partially written
/// files are not ingested too early) and rescans on a fixed interval as a
/// safety net for events the OS never delivered. Scans are idempotent:
/// already-registered files are reported as duplicates and skipped.
async fn cmd_watch(config: &Config, cooldown_seconds: u64, poll_seconds: u64) -> Result<()> {
    let inbox = &config.storage.inbox_dir;
    fs::create_dir_all(inbox)
        .with_context(|| format!("Failed to create inbox dir {}", inbox.display()))?;
    info!(inbox = %inbox.display(), "Starting inbox watcher");

    scan_once(config, false, true).await?;

    let (notify_tx, notify_rx) = std::sync::mpsc::channel();
    let mut watcher = RecommendedWatcher::new(notify_tx, NotifyConfig::default())
        .context("Failed to start filesystem watcher")?;
    watcher
        .watch(inbox, RecursiveMode::Recursive)
        .with_context(|| format!("Failed to watch inbox {}", inbox.display()))?;

    let (tx, mut rx) = mpsc::channel(256);
    std::thread::spawn(move || {
        for result in notify_rx {
            if tx.blocking_send(result).is_err() {
                break;
            }
        }
    });

    let cooldown = Duration::from_secs(cooldown_seconds);
    let mut poll = tokio::time::interval(Duration::from_secs(poll_seconds));
    poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        tokio::select! {
            maybe = rx.recv() => match maybe {
                Some(Ok(event)) if is_relevant(&event) => {
                    info!(paths = ?event.paths, "Change detected; cooling down before ingest");
                    tokio::time::sleep(cooldown).await;
                    while rx.try_recv().is_ok() {}
                    rescan(config).await;
                }
                Some(Ok(_)) => {}
                Some(Err(err)) => warn!(error = %err, "Filesystem watcher error"),
                None => break,
            },
            _ = poll.tick() => rescan(config).await,
        }
    }

    Ok(())
}

/// Run an ingestion scan, logging failures instead of killing the watcher so a
/// transient error (e.g. a locked database) is retried on the next event.
async fn rescan(config: &Config) {
    if let Err(err) = scan_once(config, false, false).await {
        warn!(error = %err, "Scan failed; will retry on next event");
    }
}

/// Returns true for events that can signal a new or changed file. Metadata-only
/// modifications (permissions, access times, etc.) are ignored to avoid
/// triggering unnecessary scans.
fn is_relevant(event: &Event) -> bool {
    !matches!(event.kind, EventKind::Modify(ModifyKind::Metadata(_)))
}

async fn cmd_scan(config: &Config, dry_run: bool) -> Result<()> {
    scan_once(config, dry_run, true).await
}

/// Scan the inbox, register new files, and index them. `reindex_unchanged`
/// controls whether previously-registered (duplicate) files are re-parsed when
/// nothing new was imported: the watcher passes `false` so it never re-parses
/// the whole inbox on a routine poll, while a manual `scan` keeps the full
/// behavior (which also retries files whose earlier parse failed).
async fn scan_once(config: &Config, dry_run: bool, reindex_unchanged: bool) -> Result<()> {
    info!(
        inbox = %config.storage.inbox_dir.display(),
        "Scanning inbox"
    );

    let files = walk_inbox(&config.storage.inbox_dir)?;
    info!(count = files.len(), "Found candidate files in inbox");

    if dry_run {
        for path in &files {
            let collection = infer_collection(path, &config.storage.inbox_dir);
            println!("{}\t{}", path.display(), collection);
        }
        return Ok(());
    }

    let db = Database::connect(&config.storage.db_path).await?;
    db.run_migrations().await?;
    info!(db = %config.storage.db_path.display(), "Database ready");

    let storage = FileStorageService::new(&config.storage.originals_dir);
    let paths: Vec<(PathBuf, String)> = files
        .iter()
        .map(|path| {
            (
                path.clone(),
                infer_collection(path, &config.storage.inbox_dir),
            )
        })
        .collect();
    let report = register_files(db.pool(), &storage, &paths).await?;

    info!(
        imported = report.imported,
        duplicates = report.duplicates,
        failed = report.failures.len(),
        "Registration complete"
    );

    for file in &report.files {
        match file {
            brain_core::RegistrationResult::Imported(f) => {
                info!(file_id = %f.file_id, mime = %f.mime_type, kind = %f.file_kind, "Imported");
            }
            brain_core::RegistrationResult::Duplicate(f) => {
                warn!(file_id = %f.file_id, mime = %f.mime_type, kind = %f.file_kind, "Duplicate");
            }
        }
    }

    let mut ingest_report = IngestionReport::new(files.len());
    ingest_report.record_imported(report.imported);
    ingest_report.record_duplicates(report.duplicates);

    if report.imported == 0 && !reindex_unchanged {
        info!("No new files; skipping re-indexing");
    } else {
        index_documents(&db, &report.files, &mut ingest_report).await;
        index_emails(&db, &storage, &report.files, &mut ingest_report).await;
        index_contacts(&db, &report.files, &mut ingest_report).await;
    }

    for failure in &report.failures {
        warn!(path = %failure.path, reason = %failure.reason, "Failed file");
        ingest_report.record_failure(failure.path.clone(), failure.reason.clone());
    }
    ingest_report.finish();

    let report_path = report_path(&config.storage.db_path);
    ingest_report.write_to(&report_path)?;
    println!("\n{}", ingest_report.summary_table());
    info!(report = %report_path.display(), "Wrote ingestion report");

    Ok(())
}

fn report_path(db_path: &std::path::Path) -> PathBuf {
    db_path.parent().map_or_else(
        || PathBuf::from("last-ingest-report.json"),
        |parent| parent.join("last-ingest-report.json"),
    )
}

/// Parse one registered file as a document, dispatching on its extension.
/// PDFs use the dedicated PDF parser, DOCX the DOCX parser, CSV/JSON the
/// structured parser, and everything else the plain-text parser.
async fn parse_registered_document(
    db: &Database,
    registered: &brain_core::RegisteredFile,
) -> anyhow::Result<Option<brain_core::DocumentRecord>> {
    if is_pdf_extension(&registered.original_path) {
        parse_pdf_document(
            db.pool(),
            &registered.original_path,
            &registered.file_id,
            &registered.collection,
        )
        .await
    } else if is_docx_extension(&registered.original_path) {
        parse_docx_document(
            db.pool(),
            &registered.original_path,
            &registered.file_id,
            &registered.collection,
        )
        .await
    } else if is_csv_extension(&registered.original_path)
        || is_json_extension(&registered.original_path)
    {
        parse_structured_document(
            db.pool(),
            &registered.original_path,
            &registered.file_id,
            &registered.collection,
        )
        .await
    } else {
        parse_text_document(
            db.pool(),
            &registered.original_path,
            &registered.file_id,
            &registered.collection,
        )
        .await
    }
}

/// Parse registered documents into the `documents` table and the FTS5 search
/// index. PDFs use the dedicated PDF parser (text PDFs are indexed, scanned or
/// broken PDFs are flagged `needs_ocr`); DOCX files use the DOCX parser (valid
/// ones are indexed, malformed ones are flagged `needs_parser_upgrade`); CSV
/// and JSON files use the structured parser (searchable text is extracted,
/// malformed ones are flagged `needs_parser_upgrade`); everything else is
/// treated as plain text or Markdown. Non-document files are skipped; parse
/// failures are recorded on the ingestion report. Successfully parsed
/// documents are also split into searchable chunks stored in the `chunks`
/// table (see `chunk_and_store_document`).
async fn index_documents(
    db: &Database,
    files: &[brain_core::RegistrationResult],
    ingest_report: &mut IngestionReport,
) {
    let mut parsed = 0usize;
    let mut needing_ocr = 0usize;
    let mut needing_parser_upgrade = 0usize;
    let mut chunks_created = 0usize;

    for file in files {
        let registered = match file {
            brain_core::RegistrationResult::Imported(f)
            | brain_core::RegistrationResult::Duplicate(f) => f,
        };
        if registered.file_kind != "document" {
            continue;
        }

        match parse_registered_document(db, registered).await {
            Ok(Some(doc)) => {
                parsed += 1;
                match doc.status.as_str() {
                    "needs_ocr" => {
                        needing_ocr += 1;
                        warn!(
                            document_id = %doc.id,
                            file_id = %doc.file_id,
                            title = %doc.title,
                            "PDF has no extractable text; marked needs_ocr"
                        );
                    }
                    "needs_parser_upgrade" => {
                        needing_parser_upgrade += 1;
                        warn!(
                            document_id = %doc.id,
                            file_id = %doc.file_id,
                            title = %doc.title,
                            format = %doc.format,
                            "Document has no extractable text; marked needs_parser_upgrade"
                        );
                    }
                    _ => {
                        info!(
                            document_id = %doc.id,
                            file_id = %doc.file_id,
                            title = %doc.title,
                            format = %doc.format,
                            "Indexed document"
                        );
                        match chunk_and_store_document(db.pool(), &doc).await {
                            Ok(stored) => {
                                chunks_created += stored.len();
                                info!(
                                    document_id = %doc.id,
                                    chunks = stored.len(),
                                    "Chunked document"
                                );
                            }
                            Err(err) => {
                                warn!(
                                    path = %registered.original_path.display(),
                                    error = %err,
                                    "Failed to chunk document"
                                );
                                ingest_report.record_failure(
                                    registered.original_path.to_string_lossy().to_string(),
                                    err.to_string(),
                                );
                            }
                        }
                    }
                }
            }
            Ok(None) => {}
            Err(err) => {
                warn!(
                    path = %registered.original_path.display(),
                    error = %err,
                    "Failed to parse document"
                );
                ingest_report.record_failure(
                    registered.original_path.to_string_lossy().to_string(),
                    err.to_string(),
                );
            }
        }
    }

    ingest_report.record_documents_parsed(parsed);
    ingest_report.record_documents_needing_ocr(needing_ocr);
    ingest_report.record_documents_needing_parser_upgrade(needing_parser_upgrade);
    ingest_report.record_chunks_created(chunks_created);
}

/// Extract and register the attachments of one email, logging each one and
/// recording failures on the ingestion report. Returns the number of
/// attachments extracted.
async fn extract_attachments_for_email(
    db: &Database,
    storage: &FileStorageService,
    registered: &brain_core::RegisteredFile,
    email: &brain_core::EmailRecord,
    ingest_report: &mut IngestionReport,
) -> usize {
    match extract_email_attachments(
        db.pool(),
        storage,
        &registered.original_path,
        &email.id,
        &registered.collection,
    )
    .await
    {
        Ok(attachments) => {
            for attachment in &attachments {
                info!(
                    email_id = %email.id,
                    file_id = %attachment.file_id,
                    name = %attachment.original_name,
                    "Extracted email attachment"
                );
            }
            attachments.len()
        }
        Err(err) => {
            warn!(
                email_id = %email.id,
                path = %registered.original_path.display(),
                error = %err,
                "Failed to extract email attachments"
            );
            ingest_report.record_failure(
                registered.original_path.to_string_lossy().to_string(),
                err.to_string(),
            );
            0
        }
    }
}

/// Parse registered emails into the `emails` table, extract their attachments
/// into `originals`, and split each email into searchable chunks indexed in the
/// `chunks` table and the FTS5 `search_index` (see `chunk_and_store_email`).
/// Only files classified as emails (`.eml`) are handled here; malformed emails
/// are recorded as failures so ingestion never blocks.
async fn index_emails(
    db: &Database,
    storage: &FileStorageService,
    files: &[brain_core::RegistrationResult],
    ingest_report: &mut IngestionReport,
) {
    let mut parsed = 0usize;
    let mut attachments_extracted = 0usize;
    let mut email_chunks = 0usize;

    for file in files {
        let registered = match file {
            brain_core::RegistrationResult::Imported(f)
            | brain_core::RegistrationResult::Duplicate(f) => f,
        };
        if registered.file_kind != "email" {
            continue;
        }
        if !is_email_extension(&registered.original_path) {
            continue;
        }

        match parse_email_document(
            db.pool(),
            &registered.original_path,
            &registered.file_id,
            &registered.collection,
        )
        .await
        {
            Ok(Some(email)) => {
                parsed += 1;
                info!(
                    email_id = %email.id,
                    file_id = %email.file_id,
                    subject = %email.subject,
                    sender = %email.sender,
                    "Imported email"
                );
                match chunk_and_store_email(db.pool(), &email).await {
                    Ok(stored) => {
                        email_chunks += stored.len();
                        info!(email_id = %email.id, chunks = stored.len(), "Chunked email");
                    }
                    Err(err) => {
                        warn!(
                            email_id = %email.id,
                            path = %registered.original_path.display(),
                            error = %err,
                            "Failed to chunk email"
                        );
                        ingest_report.record_failure(
                            registered.original_path.to_string_lossy().to_string(),
                            err.to_string(),
                        );
                    }
                }
                attachments_extracted +=
                    extract_attachments_for_email(db, storage, registered, &email, ingest_report)
                        .await;
            }
            Ok(None) => {}
            Err(err) => {
                warn!(
                    path = %registered.original_path.display(),
                    error = %err,
                    "Failed to parse email"
                );
                ingest_report.record_failure(
                    registered.original_path.to_string_lossy().to_string(),
                    err.to_string(),
                );
            }
        }
    }

    ingest_report.record_emails_parsed(parsed);
    ingest_report.record_attachments_extracted(attachments_extracted);
    ingest_report.record_chunks_created(email_chunks);
}

/// Parse registered contacts (`.vcf`) into the `contacts` table and split each
/// successfully parsed contact into searchable chunks indexed in the `chunks`
/// table and the FTS5 `search_index` (see `chunk_and_store_contact`) so contacts
/// are findable by name, phone, or email. Files classified as contacts that
/// fail to parse fall back to a row holding the raw VCF text with
/// `status = "needs_parser_upgrade"` so ingestion never blocks; parse failures
/// are recorded on the ingestion report.
async fn index_contacts(
    db: &Database,
    files: &[brain_core::RegistrationResult],
    ingest_report: &mut IngestionReport,
) {
    let mut parsed = 0usize;
    let mut needing_parser_upgrade = 0usize;
    let mut contact_chunks = 0usize;

    for file in files {
        let registered = match file {
            brain_core::RegistrationResult::Imported(f)
            | brain_core::RegistrationResult::Duplicate(f) => f,
        };
        if registered.file_kind != "contact" {
            continue;
        }
        if !is_vcf_extension(&registered.original_path) {
            continue;
        }

        match parse_vcf_contacts(
            db.pool(),
            &registered.original_path,
            &registered.file_id,
            &registered.collection,
        )
        .await
        {
            Ok(Some(contacts)) => {
                for contact in &contacts {
                    if contact.status == "needs_parser_upgrade" {
                        needing_parser_upgrade += 1;
                        warn!(
                            contact_id = %contact.id,
                            file_id = %contact.file_id,
                            name = %contact.name,
                            "No parseable vCard entries; stored raw VCF text as needs_parser_upgrade"
                        );
                        continue;
                    }
                    parsed += 1;
                    info!(
                        contact_id = %contact.id,
                        file_id = %contact.file_id,
                        name = %contact.name,
                        emails = contact.emails.len(),
                        phones = contact.phones.len(),
                        "Imported contact"
                    );
                    match chunk_and_store_contact(db.pool(), contact).await {
                        Ok(stored) => {
                            contact_chunks += stored.len();
                            info!(
                                contact_id = %contact.id,
                                chunks = stored.len(),
                                "Chunked contact"
                            );
                        }
                        Err(err) => {
                            warn!(
                                contact_id = %contact.id,
                                path = %registered.original_path.display(),
                                error = %err,
                                "Failed to chunk contact"
                            );
                            ingest_report.record_failure(
                                registered.original_path.to_string_lossy().to_string(),
                                err.to_string(),
                            );
                        }
                    }
                }
            }
            Ok(None) => {}
            Err(err) => {
                warn!(
                    path = %registered.original_path.display(),
                    error = %err,
                    "Failed to parse contacts"
                );
                ingest_report.record_failure(
                    registered.original_path.to_string_lossy().to_string(),
                    err.to_string(),
                );
            }
        }
    }

    ingest_report.record_contacts_parsed(parsed);
    ingest_report.record_contacts_needing_parser_upgrade(needing_parser_upgrade);
    ingest_report.record_chunks_created(contact_chunks);
}
