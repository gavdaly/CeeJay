# Family Brain Architecture & Decision Log

## Technical Assumptions & Locked MVP Rules

1. **Local-First & Privacy**: All models run locally (via Ollama or an OpenAI-compatible local server). Private family data must never leave the machine or be transmitted to external cloud APIs by default.
2. **Model Selection & Fallbacks**:
   - Default Chat Model: `gemma4` (configurable via TOML/env; supports fallbacks such as `gemma3`, `llama3.1`, `qwen2.5`).
   - Default Vision Model: `moondream` (configurable via TOML/env; supports fallbacks such as `llava`).
   - Default Embedding Model: `nomic-embed-text` (configurable via TOML/env).
3. **Immutability of Originals**: Original files imported into `data/originals` are never altered or overwritten by AI-generated content or summaries.
4. **Separation of Pixel Visuals vs. File Metadata**: Vision models only describe image pixels. EXIF data (date taken, GPS location, camera make/model) and filesystem metadata must be extracted separately using deterministic tools.
5. **Apple Photos Scope**: Direct parsing of Apple `Photos.sqlite` is explicitly out of scope for the MVP to keep ingestion simple, portable, and non-fragile.
6. **AnythingLLM Scope**: AnythingLLM is considered an optional prototype only, not the core architecture or backend system.
7. **Locked MVP Tech Stack**:
   - **Language**: Rust (Cargo Workspace)
   - **Backend API**: Axum
   - **Database**: SQLite
   - **Keyword Search**: SQLite FTS5
   - **Vector Search**: `sqlite-vec` (with `InMemoryVectorStore` fallback for simple local execution)
   - **Local Model Runtime**: Ollama (or OpenAI-compatible local HTTP endpoint)
   - **OCR**: Tesseract CLI sidecar
   - **HEIC Conversion**: `libheif` / `heif-convert` sidecar
   - **Accounting Engine**: Firefly III via custom Rust MCP Accounting Server
   - **Frontend UI**: Axum + HTMX dashboard

8. **Vector Storage Strategy**:
   - The `VectorStore` trait defines standard `upsert`, `search`, and `delete_by_source` operations.
   - `sqlite-vec` is designated for SQLite vector persistence.
   - `InMemoryVectorStore` provides an in-memory exact cosine similarity search fallback to ensure execution is unblocked even without external C-extensions compiled.
9. **Keyword Search Granularity (Block 030)**: Searchable text units are chunks, not whole documents. Every chunk is indexed into the FTS5 `search_index` as `source_type = "chunk"` with its own `source_id` (chunk id), document title, and collection. Once a document's full body has been chunked and indexed, its redundant whole-document FTS row is removed so a keyword search returns exactly one entry per occurrence (no duplicate matches between a document and its chunks). This keeps RAG citations at chunk granularity.


