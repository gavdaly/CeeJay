use anyhow::Result;
use brain_core::{Config, Database, FileStorageService, register_files, walk_inbox};
use clap::{Parser, Subcommand};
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
    }
}

async fn cmd_scan(config: &Config, dry_run: bool) -> Result<()> {
    info!(
        inbox = %config.storage.inbox_dir.display(),
        "Scanning inbox"
    );

    let files = walk_inbox(&config.storage.inbox_dir)?;
    info!(count = files.len(), "Found candidate files in inbox");

    if dry_run {
        for path in &files {
            println!("{}", path.display());
        }
        return Ok(());
    }

    let db = Database::connect(&config.storage.db_path).await?;
    db.run_migrations().await?;
    info!(db = %config.storage.db_path.display(), "Database ready");

    let storage = FileStorageService::new(&config.storage.originals_dir);
    let report = register_files(db.pool(), &storage, &files, "household_documents").await?;

    info!(
        imported = report.imported,
        duplicates = report.duplicates,
        skipped_errors = report.skipped_errors,
        "Registration complete"
    );

    for file in &report.files {
        match file {
            brain_core::RegistrationResult::Imported(f) => {
                info!(file_id = %f.file_id, mime = %f.mime_type, kind = %f.file_kind, "Imported")
            }
            brain_core::RegistrationResult::Duplicate(f) => {
                warn!(file_id = %f.file_id, mime = %f.mime_type, kind = %f.file_kind, "Duplicate")
            }
        }
    }

    Ok(())
}
