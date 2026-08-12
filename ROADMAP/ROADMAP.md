# Family Brain — 15-Minute LLM Execution Roadmap

## Purpose

This roadmap breaks the Family Brain project into small, 15-minute execution blocks. It is designed for an LLM coding agent or a human developer to follow step by step.

The project goal is to build a private, self-hosted household second brain that can:

- Preserve and search a deceased loved one's emails, documents, photos, and contacts.
- Allow Dad to add new documents, photos, notes, and receipts.
- Provide a chat interface powered by a local model such as Gemma 4.
- Use vision models such as Moondream or LLaVA for image captioning.
- Extract photo metadata separately, because vision models do not read EXIF/iPhone metadata automatically.
- Include a Rust MCP accounting server that can store receipt images and integrate with self-hosted accounting software.
- Present everything through a simple dashboard.

## Locked MVP Stack

Use this stack unless the user explicitly changes it.

- Language: Rust
- Workspace: Cargo workspace
- Backend API: Axum
- Database: SQLite
- Keyword search: SQLite FTS5
- Vector search: sqlite-vec for MVP, Qdrant optional later
- Local model runtime: Ollama or OpenAI-compatible local server
- Chat model: configurable, default `gemma4`, fallback `gemma3` or another local model
- Vision model: configurable, default `moondream`, fallback `llava`
- Embedding model: configurable, default `nomic-embed-text`
- OCR: Tesseract CLI sidecar
- HEIC handling: libheif or sidecar tool such as `heif-convert`
- Accounting backend: Firefly III
- MCP server: Rust, stdio JSON-RPC or Rust MCP SDK
- Frontend: Axum + HTMX for MVP, Leptos optional later
- AnythingLLM: optional prototype only, not required for MVP

## Agent Operating Rules

An LLM agent working through this file must follow these rules:

1. Work one block at a time.
2. Timebox each block to 15 minutes.
3. If a block is not finished in 15 minutes, stop and update `STATUS.md`.
4. If blocked, write the blocker in `STATUS.md` and move to the next unblocked block.
5. Do not introduce cloud APIs unless explicitly approved.
6. Do not send private family data to external services by default.
7. Keep model names configurable.
8. Prefer simple working code over perfect architecture.
9. Every Rust block should end with `cargo check` passing if possible.
10. Create a git commit after each completed block if git is available.
11. Never store secrets in committed files. Use `.env`, `.env.local`, or config ignored by git.
12. Preserve original files. AI-generated summaries/captions must never overwrite originals.
13. Vision models describe pixels. EXIF, GPS, date, camera, and Apple metadata must be extracted separately.
14. Do not attempt Apple Photos.sqlite parsing in the MVP unless explicitly requested.
15. If a choice requires a user decision, record it in `DECISIONS.md` and choose the safest default.

## Required Project Status File

After every block, update `STATUS.md` using this format:

    # Family Brain Status

    Last completed block: 000
    Current phase: Phase 0
    Next block: 001
    Last updated: YYYY-MM-DD HH:MM

    ## Completed
    - 000: Example completed block

    ## Blockers
    - None

    ## Decisions Needed
    - None

    ## Notes
    - None

## Target Repository Layout

Use this layout unless there is a strong reason not to.

    family-brain/
      Cargo.toml
      README.md
      STATUS.md
      DECISIONS.md
      config/
        default.toml
      crates/
        brain-core/
        brain-ingest/
        brain-api/
        brain-web/
        brain-mcp-accounting/
      docker/
        docker-compose.yml
      scripts/
        backup.sh
        import-sample.sh
        e2e-check.sh
      data/
        inbox/
        originals/
        thumbnails/
        receipts/
        db/
      migrations/
        001_initial.sql

## Block Format

Each block includes:

- Goal
- LLM instructions
- Artifacts
- Done when

If a block requires external setup, the LLM should produce clear instructions and continue with unblocked work.

---

# Phase Index

Each block lives in `ROADMAP/blocks/`, organized into `todo/`, `done/`, and `future/`.
Work one block at a time; update `STATUS.md` after each block.

## Todo

Next to execute, in numbered order.

### Phase 6 — Photo Metadata and Vision Pipeline

| Block | Title                         | File                                                    |
| ----- | ----------------------------- | ------------------------------------------------------- |
| `036` | Classify photo files          | [036](blocks/todo/036-classify-photo-files.md)          |
| `037` | Extract EXIF metadata         | [037](blocks/todo/037-extract-exif-metadata.md)         |
| `038` | Add HEIC fallback strategy    | [038](blocks/todo/038-add-heic-fallback-strategy.md)    |
| `039` | Generate thumbnails           | [039](blocks/todo/039-generate-thumbnails.md)           |
| `040` | Add OCR sidecar for images    | [040](blocks/todo/040-add-ocr-sidecar-for-images.md)    |
| `041` | Build vision caption client   | [041](blocks/todo/041-build-vision-caption-client.md)   |
| `042` | Compose searchable photo text | [042](blocks/todo/042-compose-searchable-photo-text.md) |
| `043` | Embed photo records           | [043](blocks/todo/043-embed-photo-records.md)           |

### Phase 7 — Search and RAG API

| Block | Title                                | File                                                        |
| ----- | ------------------------------------ | ----------------------------------------------------------- |
| `044` | Implement embedding pipeline         | [044](blocks/todo/044-implement-embedding-pipeline.md)      |
| `045` | Implement keyword search             | [045](blocks/todo/045-implement-keyword-search.md)          |
| `046` | Implement vector search              | [046](blocks/todo/046-implement-vector-search.md)           |
| `047` | Implement hybrid search              | [047](blocks/todo/047-implement-hybrid-search.md)           |
| `048` | Create Axum API skeleton             | [048](blocks/todo/048-create-axum-api-skeleton.md)          |
| `049` | Implement `/api/search`              | [049](blocks/todo/049-implement-api-search.md)              |
| `050` | Build LLM chat client                | [050](blocks/todo/050-build-llm-chat-client.md)             |
| `051` | Implement `/api/chat` with citations | [051](blocks/todo/051-implement-api-chat-with-citations.md) |
| `052` | Add citation model                   | [052](blocks/todo/052-add-citation-model.md)                |

### Phase 8 — Dad-Friendly Dashboard

| Block | Title                          | File                                                     |
| ----- | ------------------------------ | -------------------------------------------------------- |
| `054` | Build chat page                | [054](blocks/todo/054-build-chat-page.md)                |
| `055` | Build upload page              | [055](blocks/todo/055-build-upload-page.md)              |
| `056` | Build documents page           | [056](blocks/todo/056-build-documents-page.md)           |
| `057` | Build photos page              | [057](blocks/todo/057-build-photos-page.md)              |
| `058` | Build contacts page            | [058](blocks/todo/058-build-contacts-page.md)            |
| `059` | Build finance placeholder page | [059](blocks/todo/059-build-finance-placeholder-page.md) |

### Phase 9 — Rust MCP Accounting Server

| Block | Title                                 | File                                                           |
| ----- | ------------------------------------- | -------------------------------------------------------------- |
| `060` | Create MCP accounting crate skeleton  | [060](blocks/todo/060-create-mcp-accounting-crate-skeleton.md) |
| `061` | Define accounting MCP tools           | [061](blocks/todo/061-define-accounting-mcp-tools.md)          |
| `062` | Build Firefly III HTTP client         | [062](blocks/todo/062-build-firefly-iii-http-client.md)        |
| `063` | Implement `health_check` tool         | [063](blocks/todo/063-implement-health-check-tool.md)          |
| `064` | Implement `list_accounts` tool        | [064](blocks/todo/064-implement-list-accounts-tool.md)         |
| `065` | Implement `create_transaction` tool   | [065](blocks/todo/065-implement-create-transaction-tool.md)    |
| `066` | Build receipt storage service         | [066](blocks/todo/066-build-receipt-storage-service.md)        |
| `067` | Implement `attach_receipt_image` tool | [067](blocks/todo/067-implement-attach-receipt-image-tool.md)  |
| `068` | OCR receipts after attachment         | [068](blocks/todo/068-ocr-receipts-after-attachment.md)        |
| `069` | Implement `search_transactions` tool  | [069](blocks/todo/069-implement-search-transactions-tool.md)   |
| `070` | Implement `get_month_summary` tool    | [070](blocks/todo/070-implement-get-month-summary-tool.md)     |
| `071` | Connect finance data to dashboard     | [071](blocks/todo/071-connect-finance-data-to-dashboard.md)    |

### Phase 10 — Automation, Testing, and Hardening

| Block | Title                              | File                                                         |
| ----- | ---------------------------------- | ------------------------------------------------------------ |
| `072` | Add watch-folder ingestion         | [072](blocks/todo/072-add-watch-folder-ingestion.md)         |
| `073` | Add reindex command                | [073](blocks/todo/073-add-reindex-command.md)                |
| `074` | Add sample data script             | [074](blocks/todo/074-add-sample-data-script.md)             |
| `075` | Add end-to-end check script        | [075](blocks/todo/075-add-end-to-end-check-script.md)        |
| `076` | Add backup script                  | [076](blocks/todo/076-add-backup-script.md)                  |
| `077` | Add privacy and security checklist | [077](blocks/todo/077-add-privacy-and-security-checklist.md) |
| `078` | Add dad usability checklist        | [078](blocks/todo/078-add-dad-usability-checklist.md)        |
| `079` | Polish error messages              | [079](blocks/todo/079-polish-error-messages.md)              |
| `080` | Create release checklist           | [080](blocks/todo/080-create-release-checklist.md)           |

## Done

Completed blocks.

### Phase 0 — Project Control and Skeleton

| Block | Title                                     | File                                                                |
| ----- | ----------------------------------------- | ------------------------------------------------------------------- |
| `001` | Initialize repository and status tracking | [001](blocks/done/001-initialize-repository-and-status-tracking.md) |
| `002` | Write locked MVP assumptions              | [002](blocks/done/002-write-locked-mvp-assumptions.md)              |
| `003` | Create Cargo workspace                    | [003](blocks/done/003-create-cargo-workspace.md)                    |
| `004` | Create configuration file and loader      | [004](blocks/done/004-create-configuration-file-and-loader.md)      |
| `005` | Define data directories                   | [005](blocks/done/005-define-data-directories.md)                   |
| `006` | Create health-check binary                | [006](blocks/done/006-create-health-check-binary.md)                |

### Phase 1 — Local Services and Model Connectivity

| Block | Title                                   | File                                                              |
| ----- | --------------------------------------- | ----------------------------------------------------------------- |
| `007` | Create Docker Compose skeleton          | [007](blocks/done/007-create-docker-compose-skeleton.md)          |
| `008` | Document model pulling commands         | [008](blocks/done/008-document-model-pulling-commands.md)         |
| `009` | Build Ollama connectivity checker       | [009](blocks/done/009-build-ollama-connectivity-checker.md)       |
| `010` | Build embedding connectivity checker    | [010](blocks/done/010-build-embedding-connectivity-checker.md)    |
| `011` | Build vision model connectivity checker | [011](blocks/done/011-build-vision-model-connectivity-checker.md) |
| `012` | Record Firefly III setup instructions   | [012](blocks/done/012-record-firefly-iii-setup-instructions.md)   |

### Phase 2 — Core Database and Storage

| Block | Title                                     | File                                                                |
| ----- | ----------------------------------------- | ------------------------------------------------------------------- |
| `013` | Add SQLite support                        | [013](blocks/done/013-add-sqlite-support.md)                        |
| `014` | Create initial schema migration           | [014](blocks/done/014-create-initial-schema-migration.md)           |
| `015` | Add FTS5 search index                     | [015](blocks/done/015-add-fts5-search-index.md)                     |
| `016` | Add vector storage strategy               | [016](blocks/done/016-add-vector-storage-strategy.md)               |
| `017` | Implement file storage service            | [017](blocks/done/017-implement-file-storage-service.md)            |
| `018` | Implement hashing and duplicate detection | [018](blocks/done/018-implement-hashing-and-duplicate-detection.md) |

### Phase 3 — Ingestion Foundation

| Block | Title                             | File                                                        |
| ----- | --------------------------------- | ----------------------------------------------------------- |
| `019` | Create ingestion CLI              | [019](blocks/done/019-create-ingestion-cli.md)              |
| `020` | Implement inbox walker            | [020](blocks/done/020-implement-inbox-walker.md)            |
| `021` | Detect MIME type and file kind    | [021](blocks/done/021-detect-mime-type-and-file-kind.md)    |
| `022` | Create file registration pipeline | [022](blocks/done/022-create-file-registration-pipeline.md) |
| `023` | Add ingestion report output       | [023](blocks/done/023-add-ingestion-report-output.md)       |
| `024` | Add collection tagging            | [024](blocks/done/024-add-collection-tagging.md)            |

### Phase 4 — Document Ingestion

| Block | Title                          | File                                                     |
| ----- | ------------------------------ | -------------------------------------------------------- |
| `025` | Ingest plain text and Markdown | [025](blocks/done/025-ingest-plain-text-and-markdown.md) |
| `026` | Ingest PDF with fallback       | [026](blocks/done/026-ingest-pdf-with-fallback.md)       |
| `027` | Ingest DOCX with fallback      | [027](blocks/done/027-ingest-docx-with-fallback.md)      |
| `028` | Ingest CSV and JSON documents  | [028](blocks/done/028-ingest-csv-and-json-documents.md)  |
| `029` | Implement chunking service     | [029](blocks/done/029-implement-chunking-service.md)     |
| `030` | Connect chunks to FTS5         | [030](blocks/done/030-connect-chunks-to-fts5.md)         |

### Phase 5 — Email and Contact Ingestion

| Block | Title                     | File                                                |
| ----- | ------------------------- | --------------------------------------------------- |
| `031` | Parse email files         | [031](blocks/done/031-parse-email-files.md)         |
| `032` | Extract email attachments | [032](blocks/done/032-extract-email-attachments.md) |
| `033` | Chunk and index emails    | [033](blocks/done/033-chunk-and-index-emails.md)    |
| `034` | Parse VCF contacts        | [034](blocks/done/034-parse-vcf-contacts.md)        |
| `035` | Index contacts            | [035](blocks/done/035-index-contacts.md)            |

### Phase 8 — Dad-Friendly Dashboard

| Block | Title           | File                                      |
| ----- | --------------- | ----------------------------------------- |
| `053` | Scaffold web UI | [053](blocks/done/053-scaffold-web-ui.md) |

## Future

Optional future work.

### Optional Future Blocks

| Block | Title                            | File                                                         |
| ----- | -------------------------------- | ------------------------------------------------------------ |
| `F01` | Apple Photos.sqlite importer     | [F01](blocks/future/F01-apple-photos-sqlite-importer.md)     |
| `F02` | Face recognition and people tags | [F02](blocks/future/F02-face-recognition-and-people-tags.md) |
| `F03` | Qdrant migration                 | [F03](blocks/future/F03-qdrant-migration.md)                 |
| `F04` | Leptos dashboard                 | [F04](blocks/future/F04-leptos-dashboard.md)                 |
| `F05` | AnythingLLM integration          | [F05](blocks/future/F05-anythingllm-integration.md)          |
| `F06` | Mobile capture                   | [F06](blocks/future/F06-mobile-capture.md)                   |

# Definition of Done for MVP

The MVP is done when:

1. `cargo check` passes.
2. `brain-doctor` verifies config, directories, Ollama, embedding, and vision connectivity.
3. Documents, emails, contacts, and photos can be imported from inbox.
4. Original files are preserved.
5. Photo metadata is extracted separately from vision captioning.
6. Hybrid search returns relevant results.
7. Chat answers include citations and do not invent memories.
8. Dad can upload files through a browser.
9. Dad can view photos, documents, contacts, and finance summary.
10. MCP accounting server can create a transaction and store a receipt image.
11. Receipts are searchable.
12. Backup script creates a restorable archive.
13. `STATUS.md`, `DECISIONS.md`, and docs are up to date.

# Start Instruction for LLM Agent

Begin with Block 001. After completing each block, update `STATUS.md`, commit if possible, and then proceed to the next block. If any block requires a human decision, choose the safest local-first default, record the decision in `DECISIONS.md`, and continue.
