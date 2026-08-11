# Block 006 — Create health-check binary

- Phase: Phase 0 — Project Control and Skeleton
- Block ID: `006`

---

- Timebox: 15 minutes
- Goal: Provide a simple binary that verifies config and directories.
- LLM instructions:
  1. Add a binary target named `brain-doctor` in `brain-core` or `brain-ingest`.
  2. Load config.
  3. Check that required directories exist.
  4. Print a success or failure report.
- Artifacts:
  - `brain-doctor` binary
- Done when:
  - Running `cargo run --bin brain-doctor` prints a useful status report.

---
