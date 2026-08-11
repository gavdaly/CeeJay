# Block 026 — Ingest PDF with fallback

- Phase: Phase 4 — Document Ingestion
- Block ID: `026`

---

- Timebox: 15 minutes
- Goal: Extract text from PDFs where possible.
- LLM instructions:
  1. Add PDF text extraction crate.
  2. If extraction fails, log error and mark document as `needs_ocr`.
  3. Store partial metadata.
  4. Do not block ingestion on failed PDFs.
- Artifacts:
  - PDF parser
  - `needs_ocr` flag
- Done when:
  - A simple text PDF can be imported or flagged.
