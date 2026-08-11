# Family Brain Architecture & Decision Log

## Architecture Principles

1. **Local-First & Privacy**: All models run locally (via Ollama or local API server). Private family data must never leave the machine.
2. **Immutability of Originals**: Original files imported into `data/originals` are never altered or overwritten by AI-generated content.
3. **Separation of Pixel vs. Metadata**: Photo visual captions (from vision models like Moondream/LLaVA) describe pixel content only. EXIF, GPS, camera metadata, and date details are extracted separately.
4. **Simple & Robust**: Simple working Rust code is preferred over overly complex abstraction layers.

## Decided Stack

- **Language**: Rust (Cargo Workspace)
- **Backend API**: Axum
- **Database**: SQLite + FTS5
- **Vector Storage**: `sqlite-vec` for MVP
- **Local Model Server**: Ollama / OpenAI-compatible local server
- **Default Chat Model**: `gemma4` (configurable, fallback to `gemma3`, `llama3.1`, or `qwen2.5`)
- **Default Vision Model**: `moondream` (configurable, fallback to `llava`)
- **Default Embedding Model**: `nomic-embed-text`
- **OCR**: Tesseract CLI sidecar
- **Accounting**: Firefly III integration via Rust MCP Accounting Server
- **Frontend**: Axum + HTMX dashboard
