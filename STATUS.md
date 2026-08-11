# Family Brain Status

Last completed block: 035
Current phase: Phase 5 — Email and Contact Ingestion
Next block: 036
Last updated: 2026-08-11 04:02

## Completed
- 001: Initialize repository and status tracking
- 002: Write locked MVP assumptions
- 003: Create Cargo workspace
- 004: Create configuration file and loader
- 005: Define data directories
- 006: Create health-check binary
- 007: Create Docker Compose skeleton
- 008: Document model pulling commands
- 009: Build Ollama connectivity checker
- 010: Build embedding connectivity checker
- 011: Build vision model connectivity checker
- 012: Record Firefly III setup instructions
- 013: Add SQLite support
- 014: Create initial schema migration
- 015: Add FTS5 search index
- 016: Add vector storage strategy
- 017: Implement file storage service
- 018: Implement hashing and duplicate detection
- 019: Create ingestion CLI
- 020: Implement inbox walker
- 021: Detect MIME type and file kind
- 022: Create file registration pipeline
- 023: Add ingestion report output
- 024: Add collection tagging
- 025: Ingest plain text and Markdown
- 026: Ingest PDF with fallback
- 027: Ingest DOCX with fallback
- 028: Ingest CSV and JSON documents
- 029: Implement chunking service
- 030: Connect chunks to FTS5
- 031: Parse email files
- 032: Extract email attachments
- 053: Scaffold web UI (completed out of order per user request; 026–052 not yet done)
- 033: Chunk and index emails
- 034: Parse VCF contacts
- 035: Index contacts















## Blockers
- None

## Decisions Needed
- None

## Notes
- Created project skeleton in family-brain directory with git tracking and ignore rules.
- Block 019 added the `brain-ingest` CLI binary with a `scan` subcommand, tracing output, config loading, DB open/migrations, and graceful failure when the inbox is missing.
- Block 020 added `walk_inbox` in `brain-core` using `walkdir`, skipping hidden files/dirs and temp/backup files, sorted output, plus a `scan --dry-run` flag that lists candidate files and logs the total count.
- Block 021 added `file_type.rs` in `brain-core` with a `FileKind` enum (`document`, `photo`, `email`, `contact`, `unknown`) and `classify_file` for extension-based MIME and kind detection. `StoredFileResult` now carries `mime_type` and `file_kind`.
- Block 022 added `registration.rs` with `register_files` (hash, store original, insert into `files` only if new, return file IDs) and `file_id_by_path`. The `scan` command now registers inbox files into the `household_documents` collection, logging imported/duplicate/skipped counts.
- Block 023 added `report.rs` in `brain-core` with `IngestionReport` and `IngestFailure`. `RegistrationReport` now records per-file failure reasons instead of just a count. `scan` prints an ingestion summary table and writes `data/db/last-ingest-report.json`.
- Block 024 added `collections.rs` in `brain-core` with `infer_collection`, mapping inbox subfolders (`legacy_emails`, `legacy_documents`, `legacy_photos`, `legacy_contacts`, `household_documents`, `household_photos`, `receipts`) to collections; unknown folders and the inbox root default to `household_documents`. `register_files` now takes per-file `(path, collection)` pairs, and `scan --dry-run` prints each file's inferred collection.
- Block 053 skipped ahead per user request. Added `brain-web` binary (Axum 0.8) with a server-rendered base layout in `crates/brain-web/src/layout.rs` and nav for Home, Search, Photos, Documents, Contacts, Finance, Upload. Routes in `main.rs`; pages in `pages.rs`; static CSS at `assets/style.css` and vendored HTMX at `assets/htmx.min.js` (served locally, no CDN). Listens on `config/app.host:port` (default 127.0.0.1:8080). Verified: `cargo check` passes, all routes return 200, and the dashboard renders in a browser.
- Block 025 added `text_parser.rs` in `brain-core` with `parse_text_document` (reads UTF-8 `.txt`/`.md`, infers title from Markdown H1 or filename stem, inserts into `documents`, indexes into FTS5 as `source_type=document`). Re-parsing the same file is idempotent (old `documents` row + FTS rows removed first). `RegisteredFile` now carries `collection` and `original_path`. `IngestionReport` gained `documents_parsed`. `scan` now parses and indexes registered documents, counting parse failures. Verified: `cargo check` passes, 38 tests pass, and a sample `.txt` + `.md` were searchable via FTS5 after `brain-ingest scan` (and stayed non-duplicated on rescan).
- Block 026 added `pdf_parser.rs` in `brain-core` (depends on `pdf-extract` 0.12). `parse_pdf_document` extracts the text layer; successful PDFs are inserted into `documents` as `format=pdf`, `status=indexed` and indexed into FTS5; failed or textless PDFs are recorded with `status=needs_ocr` (partial metadata, body empty, not indexed) so ingestion never blocks. Idempotent rescans (old rows removed first). `IngestionReport` gained `documents_needing_ocr`; `scan` dispatches PDFs to the PDF parser and everything else to the text parser. Verified: `cargo check` passes, 42 tests pass, and a live scan indexed a text PDF (searchable via FTS5) while flagging a garbage PDF as `needs_ocr`.
- Block 027 added `docx_parser.rs` in `brain-core` (depends on `zip` 2.4 and `quick-xml` 0.37). `extract_docx_text` opens `.docx` as a ZIP archive, reads `word/document.xml`, and pulls visible text out of `<w:t>` elements (newline per `<w:p>`). `parse_docx_document` inserts successful DOCX files as `format=docx`, `status=indexed` and indexes them into FTS5; malformed or textless files are recorded with `status=needs_parser_upgrade` (partial metadata, not indexed) so ingestion never blocks. Idempotent rescans. `IngestionReport` gained `documents_needing_parser_upgrade`; `scan` now dispatches PDF → PDF parser, DOCX → DOCX parser, everything else → text parser. Verified: `cargo check` passes, 47 tests pass (5 new), and a live scan indexed a sample DOCX (searchable via FTS5) while flagging a broken DOCX as `needs_parser_upgrade`; rescan was idempotent.
- Block 028 added `structured_parser.rs` in `brain-core` (depends on `csv` 1.3). `parse_csv_to_text` renders CSV rows as ` | `-joined lines with the header row first (quoted fields handled by the csv crate); `parse_json_to_text` turns top-level JSON objects into `key: value` lines (nested values summarized) and pretty-prints anything else. `parse_structured_document` inserts `.csv`/`.json` as `format=csv|json`, `status=indexed` and indexes into FTS5; malformed files are recorded as `needs_parser_upgrade`. Files larger than 1 MB are truncated to the first 1 MB for MVP. Idempotent rescans. `scan` now dispatches CSV/JSON to the structured parser; `cargo check` passes, 57 tests pass (10 new), and a live scan indexed a sample CSV + JSON (both searchable via FTS5).
- Block 029 added `chunking.rs` in `brain-core` with `chunk_text` (overlapping character-window splitting; ~2500 chars target, ~100 chars overlap, boundaries prefer paragraph/line breaks; char-based slicing so UTF-8 is safe), the `TextChunk` struct (preserves `source_type`, `source_id`, `file_id`, `chunk_index`, `title`, `body`, `collection`), `store_chunks`, `delete_chunks_for_file`/`delete_source_chunks`, and `chunk_and_store_document` (idempotent: deletes old chunks for the file first, then inserts into the `chunks` table). `IngestionReport` gained `chunks_created`; `brain-ingest scan` now chunks every successfully indexed document and counts failures. Verified: `cargo check` passes, 65 tests pass (8 new), and a live 26,700-char `memoirs.txt` produced 12 chunk rows (sized ≤ 2500 chars) with 0 orphaned chunks after an idempotent rescan.
- Block 030 connected chunks to FTS5. `SearchIndex::index_chunks` now inserts one `search_index` row per chunk (`source_type="chunk"`, `source_id` = chunk id, document title, collection, chunk body); `SearchIndex::delete_chunks_for_file` removes stale chunk FTS rows before re-chunking so reindexing stays idempotent (0 orphaned FTS rows). `chunk_and_store_document` now runs delete-FTS → delete-chunks-table → store → index-chunks, and removes the redundant whole-document FTS row once its full body lives in indexed chunks (decision #9 in `DECISIONS.md`). Verified: `cargo check` passes, 68 tests pass (3 new), and a live scan indexed 14 chunks across `addresses.csv`/`grandma.json`/`memoirs.txt`, all keyword-searchable via FTS5 (e.g. `MATCH 'Galway'` returns chunk rows with `<b>` snippets); rescan stays at 14 chunks with no orphans.
- Block 031 added `email_parser.rs` in `brain-core` (depends on `mail-parser` 0.11.6). `parse_email_document` parses `.eml` messages with `MessageParser::new().with_minimal_headers()`, extracting subject, sender, recipients, cc, date (RFC3339), text body and HTML body, then inserts into the `emails` table. Addresses are rendered as `Name <email>`; groups are flattened; missing subjects fall back to `(no subject)`. Idempotent rescans (old row deleted first). `IngestionReport` gained `emails_parsed`; `scan` gained an `index_emails` step dispatching files classified as `email` to the parser (malformed `.eml` recorded as failures). Verified: `cargo check` passes, 73 tests pass (5 new), and a live scan imported `data/inbox/legacy_emails/easter-1976.eml` into the `emails` table (subject/sender/recipients/cc/date all correct), with rescan idempotent.
- Block 032 added `extract_email_attachments` to `email_parser.rs`: it parses the `.eml` again, walks `message.attachments()`, writes each part (with a filename, including nameless inline binaries given a content-type-derived name) to a temp file, stores it in `data/originals` via `FileStorageService`, registers it in `files` with `source_type=email_attachment` (new `003_email_attachments.sql` migration adds the `email_attachments` link table plus a guarded `files.source_type` column defaulting to `inbox`), and inserts an `email_attachments` row linking `email_id` → `file_id`. Re-runs are idempotent: SHA-256 dedup reuses existing file records so no duplicate rows, and old links are cascade-deleted with the previous email row. `register_file`/`import_file` now take a `source_type` argument (inbox registration passes `inbox`). `IngestionReport` gained `attachments_extracted`; `brain-ingest scan` calls the extractor after each email parse. Verified: `cargo check` passes, 75 tests pass (2 new), and a live scan extracted a `.jpg` (photo) and `.pdf` (document) attachment linked to their email, with rescan idempotent (2 files / 2 links, no growth).
- Block 033 added `compose_email_searchable_text` and `chunk_and_store_email` to `email_parser.rs`. Emails are now searchable: `compose_email_searchable_text` prepends a metadata block (subject, from, to, date, cc) to the text body so searching any of those fields finds the email, and `chunk_and_store_email` splits the composed text with the existing `chunk_text` (~2500 chars), stores chunks in the `chunks` table as `source_type="email"`, `source_id` = email id, `title` = subject (citation metadata, joinable back to the email row), and indexes each chunk into the FTS5 `search_index` as `source_type="chunk"`. Re-runs are idempotent (old chunks + FTS rows deleted by file_id first). `brain-ingest scan` now chunks every parsed email and counts email chunks in `chunks_created`. Verified: `cargo check` passes, 79 tests pass (4 new), and a live scan made `easter-1976.eml` searchable — subject phrase (`Easter Sunday`), sender (`Granny Collins`), and body phrase (`hot cross buns`) all return the email with snippets; rescan stays at 1 chunk / 1 FTS row with no orphans.
- Block 034 added `vcf_parser.rs` in `brain-core`. `parse_vcf_contacts` reads `.vcf`/`.vcard` files, unfolds folded lines, splits them into per-`BEGIN:VCARD` entries, and extracts name (FN, falling back to `N`), emails, phones, organization, and notes; vCard 2.1 `QUOTED-PRINTABLE` values are decoded (UTF-8 with Latin-1 fallback) and backslash escapes unescaped. Each entry is inserted into the `contacts` table as `status="indexed"` with phones/emails stored as JSON arrays; files with no parseable entries (or `BEGIN:VCARD` blocks with no recognizable fields) fall back to a single row holding the raw VCF text in `notes` with `status="needs_parser_upgrade"` so ingestion never blocks. Idempotent rescans (old rows deleted first). `IngestionReport` gained `contacts_parsed` and `contacts_needing_parser_upgrade`; `brain-ingest scan` gained an `index_contacts` step dispatching files classified as `contact`. Verified: `cargo check` passes, 89 tests pass (10 new), and a live scan imported `data/inbox/legacy_contacts/family-contacts.vcf` into 3 `contacts` rows (Mary O'Brien, Seamus Collins, and Uwe Dübbers — the last exercising quoted-printable decoding), with rescan idempotent (3 rows, no growth).
- Block 035 made contacts searchable. `vcf_parser.rs` gained `compose_contact_searchable_text` (a `Name/Phone/Email/Organization/Notes` metadata block so any of those fields finds the contact) and `chunk_and_store_contact`, which splits that text with the existing `chunk_text`, stores chunks as `source_type="contact"`, `source_id` = contact id, `title` = contact name (citation metadata), `file_id` + `collection` preserved, and indexes each chunk into FTS5 as `source_type="chunk"`. Since `parse_vcf_contacts` regenerates contact ids on every parse, it now also deletes the file's old contact chunks + their FTS rows when it removes the previous contact rows (per-file, so multiple contacts sharing one `.vcf` never clobber each other — an FTS cleanup bug found and fixed during live testing). `SearchIndex` gained `delete_chunks_for_source` for per-source FTS cleanup. `brain-ingest scan`'s `index_contacts` now chunks every `indexed` contact and counts them into `chunks_created`. Verified: `cargo check` passes, 92 tests pass (3 new), and a live scan made `family-contacts.vcf` searchable — name (`Mary`), phone (`555-0103`), and email (`seamus.collins@example.com`) all return the right contact; rescan stays at 3 contact chunks / 18 FTS chunk rows with no orphans.
