# Block 018 — Implement hashing and duplicate detection

- Phase: Phase 2 — Core Database and Storage
- Block ID: `018`

---

- Timebox: 15 minutes
- Goal: Prevent duplicate imports.
- LLM instructions:
  1. Use SHA-256 or BLAKE3.
  2. Hash file content before import.
  3. Check `files.sha256` in SQLite.
  4. If duplicate exists, return existing file record instead of importing again.
  5. Add unit test.
- Artifacts:
  - Hashing module
  - Duplicate detection logic
- Done when:
  - Importing the same file twice does not create duplicate records.

---
