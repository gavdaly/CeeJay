# Block 033 — Chunk and index emails

- Phase: Phase 5 — Email and Contact Ingestion
- Block ID: `033`

---

- Timebox: 15 minutes
- Goal: Make emails searchable.
- LLM instructions:
  1. Build searchable text from subject, sender, recipients, date, and body.
  2. Chunk long bodies.
  3. Insert chunks into SQLite and FTS5.
  4. Include citation metadata.
- Artifacts:
  - Email indexing pipeline
- Done when:
  - Searching for an email subject or phrase returns the email.
