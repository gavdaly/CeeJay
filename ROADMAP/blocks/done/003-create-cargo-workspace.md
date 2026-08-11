# Block 003 — Create Cargo workspace

- Phase: Phase 0 — Project Control and Skeleton
- Block ID: `003`

---

- Timebox: 15 minutes
- Goal: Create the Rust workspace and crate placeholders.
- LLM instructions:
  1. Create a root `Cargo.toml` workspace.
  2. Add crates: `brain-core`, `brain-ingest`, `brain-api`, `brain-web`, `brain-mcp-accounting`.
  3. Make each crate compile with a minimal `lib.rs` or `main.rs`.
  4. Add workspace dependencies for `anyhow`, `thiserror`, `serde`, `serde_json`, `tokio`, `tracing`, and `tracing-subscriber`.
- Artifacts:
  - Root `Cargo.toml`
  - Five crate folders
- Done when:
  - `cargo check` passes.
