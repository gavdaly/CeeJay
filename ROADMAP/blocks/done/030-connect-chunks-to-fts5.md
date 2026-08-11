# Block 030 — Connect chunks to FTS5

- Phase: Phase 4 — Document Ingestion
- Block ID: `030`

---

- Timebox: 15 minutes
- Goal: Make text chunks keyword searchable.
- LLM instructions:
  1. For each chunk, insert into `search_index`.
  2. Use source type and source ID.
  3. Include document title if available.
  4. Avoid duplicate FTS entries by deleting old rows before reindexing.
- Artifacts:
  - FTS chunk indexing
- Done when:
  - Keyword search returns chunk matches.

---
