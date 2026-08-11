# Block 072 — Add watch-folder ingestion

- Phase: Phase 10 — Automation, Testing, and Hardening
- Block ID: `072`

---

- Timebox: 15 minutes
- Goal: Automatically import files placed in inbox.
- LLM instructions:
  1. Add a worker loop or scheduled command.
  2. Scan `data/inbox` every N seconds or minutes.
  3. Import new files.
  4. Move processed files out of inbox or mark them processed.
- Artifacts:
  - Watch folder worker
- Done when:
  - Dropping a file into inbox eventually imports it.
