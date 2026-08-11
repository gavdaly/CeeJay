# Block 025 — Ingest plain text and Markdown

- Phase: Phase 4 — Document Ingestion
- Block ID: `025`

---

- Timebox: 15 minutes
- Goal: Parse simple text documents.
- LLM instructions:
  1. Add parser for `.txt` and `.md`.
  2. Read UTF-8 content.
  3. Insert into `documents` table.
  4. Add title from filename if missing.
  5. Insert into FTS5 index.
- Artifacts:
  - Text parser
- Done when:
  - A `.txt` or `.md` file becomes searchable.
