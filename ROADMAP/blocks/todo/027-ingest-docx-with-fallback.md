# Block 027 — Ingest DOCX with fallback

- Phase: Phase 4 — Document Ingestion
- Block ID: `027`

---

- Timebox: 15 minutes
- Goal: Extract basic text from DOCX files.
- LLM instructions:
  1. Treat `.docx` as ZIP.
  2. Read `word/document.xml`.
  3. Extract visible text using a simple XML parser.
  4. If too complex, store file and mark `needs_parser_upgrade`.
- Artifacts:
  - DOCX parser or fallback flag
- Done when:
  - DOCX files are either parsed or safely flagged.
