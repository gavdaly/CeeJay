# Block 019 — Create ingestion CLI

- Phase: Phase 3 — Ingestion Foundation
- Block ID: `019`

---

- Timebox: 15 minutes
- Goal: Create the main ingestion binary.
- LLM instructions:
  1. Add binary `brain-ingest`.
  2. Support subcommand: `scan`.
  3. Make it read config and open database.
  4. Add tracing output.
  5. Ensure it fails gracefully if inbox is missing.
- Artifacts:
  - `brain-ingest` binary
- Done when:
  - `cargo run --bin brain-ingest -- scan` runs.
