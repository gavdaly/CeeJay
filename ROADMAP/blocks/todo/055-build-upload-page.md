# Block 055 — Build upload page

- Phase: Phase 8 — Dad-Friendly Dashboard
- Block ID: `055`

---

- Timebox: 15 minutes
- Goal: Let Dad add files without terminal.
- LLM instructions:
  1. Create HTML file upload form.
  2. POST files to `/api/uploads`.
  3. Save uploaded files into `data/inbox/household_documents` or `data/inbox/receipts` based on user choice.
  4. Trigger ingestion manually or queue it.
- Artifacts:
  - Upload endpoint
  - Upload page
- Done when:
  - A file uploaded through browser appears in inbox.
