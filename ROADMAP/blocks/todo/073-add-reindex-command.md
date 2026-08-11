# Block 073 — Add reindex command

- Phase: Phase 10 — Automation, Testing, and Hardening
- Block ID: `073`

---

- Timebox: 15 minutes
- Goal: Allow rebuilding search indexes.
- LLM instructions:
  1. Add CLI command: `brain-ingest reindex`.
  2. Rebuild FTS5 rows from chunks.
  3. Optionally rebuild embeddings.
  4. Warn if embedding model changed.
- Artifacts:
  - Reindex command
- Done when:
  - Search index can be rebuilt safely.
