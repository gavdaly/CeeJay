# Block 013 — Add SQLite support

- Phase: Phase 2 — Core Database and Storage
- Block ID: `013`

---

- Timebox: 15 minutes
- Goal: Add SQLite connection and migration foundation.
- LLM instructions:
  1. Add SQLx or rusqlite to `brain-core`.
  2. Use SQLite file path from config.
  3. Create `data/db/brain.sqlite` if missing.
  4. Add a migration runner concept.
- Artifacts:
  - Database module
  - Migration runner stub
- Done when:
  - App can open SQLite database.
