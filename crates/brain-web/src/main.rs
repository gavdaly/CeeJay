use std::net::{IpAddr, SocketAddr};

use anyhow::{Context, Result};
use axum::{routing::get, Router};
use brain_core::Config;
use tracing::info;
use tracing_subscriber::EnvFilter;

mod layout;
mod pages;

#[derive(Clone)]
struct AppState {
    config: Config,
}

#[tokio::main]
async fn main() -> Result<()> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let config = Config::load_default()?;
    let state = AppState {
        config: config.clone(),
    };

    let app = Router::new()
        .route("/", get(pages::home))
        .route("/search", get(pages::search))
        .route("/photos", get(pages::photos))
        .route("/documents", get(pages::documents))
        .route("/contacts", get(pages::contacts))
        .route("/finance", get(pages::finance))
        .route("/upload", get(pages::upload))
        .route("/static/style.css", get(pages::style_css))
        .route("/static/htmx.min.js", get(pages::htmx_js))
        .with_state(state);

    let host: IpAddr = config
        .app
        .host
        .parse()
        .with_context(|| format!("Invalid host in config: {}", config.app.host))?;
    let addr = SocketAddr::new(host, config.app.port);
    info!(%addr, "Family Brain dashboard listening");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .with_context(|| format!("Failed to bind to {addr}"))?;
    axum::serve(listener, app).await?;
    Ok(())
}
