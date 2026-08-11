# Block 004 — Create configuration file and loader

- Phase: Phase 0 — Project Control and Skeleton
- Block ID: `004`

---

- Timebox: 15 minutes
- Goal: Create a central config file and load it from Rust.
- LLM instructions:
  1. Create `config/default.toml`.
  2. Add sections for `app`, `models`, `ollama`, `vector`, `storage`, `accounting`, and `ingestion`.
  3. Implement config loading in `brain-core`.
  4. Use serde structs that match the TOML file.
  5. Fail with a clear error if config is missing.
- Artifacts:
  - `config/default.toml`
  - Config structs in `brain-core`
- Done when:
  - A small test or binary can load config successfully.
