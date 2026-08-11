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

- `data/inbox/`: Dropping ground for raw files (documents, emails, photos, receipts, VCF contacts) awaiting ingestion.
- `data/originals/`: Read-only storage for immutable original family files indexed by stable ID paths.
- `data/thumbnails/`: Web-ready image thumbnails generated for dashboard browsing (e.g. 512px max dimension).
- `data/receipts/`: Structured local storage for scanned/uploaded receipt images (`data/receipts/YYYY/MM/uuid.ext`).
- `data/db/`: Contains the core SQLite database file (`brain.sqlite`) storing metadata, chunks, search indices, and vector embeddings.


## Getting Started

See `docs/models.md` for local model preparation and run `cargo run --bin brain-doctor` to check system health.
