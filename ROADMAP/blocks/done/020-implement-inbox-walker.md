# Block 020 — Implement inbox walker

- Phase: Phase 3 — Ingestion Foundation
- Block ID: `020`

---

- Timebox: 15 minutes
- Goal: Recursively list candidate files from inbox.
- LLM instructions:
  1. Use `walkdir`.
  2. Ignore hidden files and temp files.
  3. Return a list of paths.
  4. Add dry-run output.
  5. Log total file count.
- Artifacts:
  - Walker module
- Done when:
  - The CLI lists files in `data/inbox`.
