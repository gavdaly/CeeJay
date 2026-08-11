# Block 031 — Parse email files

- Phase: Phase 5 — Email and Contact Ingestion
- Block ID: `031`

---

- Timebox: 15 minutes
- Goal: Import basic email metadata and body.
- LLM instructions:
  1. Use an email parsing crate such as `mail-parser`.
  2. Support `.eml` first.
  3. Extract subject, from, to, cc, date, text body, HTML body.
  4. Store in `emails` table.
  5. Prefer plain text body for search.
- Artifacts:
  - Email parser
- Done when:
  - A sample `.eml` file is imported.
