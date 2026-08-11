use anyhow::Result;
use brain_core::{Config, Database};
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
    Scan,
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
        Commands::Scan => cmd_scan(&config).await,
    }
}

async fn cmd_scan(config: &Config) -> Result<()> {
    info!(
        inbox = %config.storage.inbox_dir.display(),
        "Scanning inbox"
    );

    if !config.storage.inbox_dir.exists() {
        warn!(
            inbox = %config.storage.inbox_dir.display(),
            "Inbox directory missing"
        );
        anyhow::bail!(
            "Inbox directory does not exist: {}",
            config.storage.inbox_dir.display()
        );
    }

    let db = Database::connect(&config.storage.db_path).await?;
    db.run_migrations().await?;
    info!(db = %config.storage.db_path.display(), "Database ready");

    info!("Scan complete. No files registered yet (walker arrives in block 020).");
    Ok(())
}
