# Family Brain

Private, self-hosted household second brain built with Rust.

## Features

- **Document & File Ingestion**: Ingest emails, text/MD, PDF, DOCX, CSV/JSON, contacts (VCF), and photos.
- **Privacy First**: Local-first processing with local LLMs (Ollama, Gemma 4, Moondream/LLaVA, nomic-embed-text).
- **Hybrid Search**: Fast SQLite FTS5 keyword search combined with vector embeddings via `sqlite-vec`.
- **Photo Metadata & Vision**: Separate extraction of EXIF/GPS metadata from visual pixel captions.
- **Accounting Integration**: Rust MCP Accounting Server integrated with Firefly III and local receipt storage.
- **Dad-Friendly Dashboard**: Axum + HTMX server-rendered web dashboard for search, chat, upload, photos, and finance.

## Data Directory Structure

- `data/inbox`: Place files here to be scanned and ingested.
- `data/originals`: Irreplaceable original files stored by stable ID paths.
- `data/thumbnails`: Web-ready photo thumbnails.
- `data/receipts`: Local storage for financial receipt images and metadata.
- `data/db`: Local SQLite database file (`brain.sqlite`).

## Getting Started

See `docs/models.md` for local model preparation and run `cargo run --bin brain-doctor` to check system health.
