# Family Brain — Agent Guide

Family Brain is a private, self-hosted household second brain built in Rust. It ingests
emails, documents, photos, contacts, and receipts, then makes them searchable through a
local LLM chat interface. A full 15-minute block-based execution roadmap lives in
[`ROADMAP/ROADMAP.md`](ROADMAP/ROADMAP.md).

## Project status

- Read [`STATUS.md`](STATUS.md) first. It tracks the last completed block, the current
  phase, the next block to execute, blockers, and decisions.
- Read [`DECISIONS.md`](DECISIONS.md) for all locked architecture and stack decisions.
- Read [`AGENTS.md`](AGENTS.md) (this file) before doing any work.

## How work is structured

- The roadmap is split into one file per block under [`ROADMAP/blocks/`](ROADMAP/blocks/),
  organized into three status folders:
  - `ROADMAP/blocks/todo/` — blocks not yet started.
  - `ROADMAP/blocks/done/` — completed blocks.
  - `ROADMAP/blocks/future/` — optional future blocks (F01–F06).
- `ROADMAP/ROADMAP.md` is an index with links to each block file.
- Work **one block at a time**, in numbered order, starting from the `Next block` in
  `STATUS.md`. When a block is finished, move its file from `todo/` to `done/` and update
  `STATUS.md`.

## Operating rules (from the roadmap)

1. Work one block at a time; timebox each block to 15 minutes.
2. If a block is not finished in 15 minutes, stop and update `STATUS.md`.
3. If blocked, write the blocker in `STATUS.md` and move to the next unblocked block.
4. Do not introduce cloud APIs unless explicitly approved.
5. Do not send private family data to external services by default.
6. Keep model names configurable.
7. Prefer simple working code over perfect architecture.
8. Every Rust block should end with `cargo check` passing if possible.
9. Create a git commit after each completed block if git is available.
10. Never store secrets in committed files. Use `.env`, `.env.local`, or config ignored by git.
11. Preserve original files. AI-generated summaries/captions must never overwrite originals.
12. Vision models describe pixels. EXIF, GPS, date, camera, and Apple metadata must be
    extracted separately.
13. Do not attempt Apple Photos.sqlite parsing in the MVP unless explicitly requested.
14. If a choice requires a user decision, record it in `DECISIONS.md` and choose the safest
    local-first default.

## After every block

1. Update `STATUS.md` using the template in `ROADMAP/ROADMAP.md`:
   - Last completed block
   - Current phase
   - Next block
   - Last updated timestamp
   - Completed list, blockers, decisions, notes
2. Commit the block's changes if git is available.

## Verification commands

- `cargo check` — verify the Rust workspace compiles.
- `cargo fmt --all -- --check` — verify formatting.
- `cargo clippy --workspace --all-targets -- -D warnings` — verify lints.
- `cargo run --bin brain-doctor` — verify config, directories, and model connectivity.
- `cargo run --bin brain-ingest -- scan` — run ingestion against `data/inbox`.

## Pre-commit checks

`scripts/hooks/pre-commit` runs `cargo fmt --check` and
`cargo clippy --workspace --all-targets -- -D warnings` before every commit.
Enable it per clone with `git config core.hooksPath scripts/hooks`. If a commit
is rejected, fix the reported issue, re-stage, and retry.

## Target repository layout

    family-brain/
      Cargo.toml
      README.md
      STATUS.md
      DECISIONS.md
      AGENTS.md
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
        hooks/
          pre-commit
      data/
        inbox/
        originals/
        thumbnails/
        receipts/
        db/
      migrations/
        001_initial.sql
      ROADMAP/
        ROADMAP.md
        blocks/
          todo/
          done/
          future/

## Locked MVP stack

- Language: Rust (Cargo workspace)
- Backend API: Axum
- Database: SQLite
- Keyword search: SQLite FTS5
- Vector search: `sqlite-vec` for MVP, Qdrant optional later
- Local model runtime: Ollama or OpenAI-compatible local server
- Chat model: configurable, default `gemma4`, fallback `gemma3` or another local model
- Vision model: configurable, default `moondream`, fallback `llava`
- Embedding model: configurable, default `nomic-embed-text`
- OCR: Tesseract CLI sidecar
- HEIC handling: `libheif` / `heif-convert` sidecar
- Accounting backend: Firefly III
- MCP server: Rust, stdio JSON-RPC or Rust MCP SDK
- Frontend: Axum + HTMX for MVP, Leptos optional later
- AnythingLLM: optional prototype only, not required for MVP
