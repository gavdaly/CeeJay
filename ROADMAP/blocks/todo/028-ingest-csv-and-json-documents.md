# Block 028 — Ingest CSV and JSON documents

- Phase: Phase 4 — Document Ingestion
- Block ID: `028`

---

- Timebox: 15 minutes
- Goal: Support structured household files.
- LLM instructions:
  1. Parse CSV into text rows.
  2. Parse JSON into pretty-printed text or key-value summary.
  3. Store in documents table.
  4. Limit very large files to first N bytes for MVP.
- Artifacts:
  - CSV/JSON parser
- Done when:
  - Small CSV/JSON files are searchable.
