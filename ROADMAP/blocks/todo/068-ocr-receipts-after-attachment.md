# Block 068 — OCR receipts after attachment

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `068`

---

- Timebox: 15 minutes
- Goal: Make receipt text searchable.
- LLM instructions:
  1. Run Tesseract on stored receipt image.
  2. Store OCR text in `receipts.ocr_text`.
  3. Insert into FTS5 with collection `finance_receipts`.
  4. If OCR fails, flag receipt but keep transaction intact.
- Artifacts:
  - Receipt OCR pipeline
- Done when:
  - Receipt text can be searched later.
