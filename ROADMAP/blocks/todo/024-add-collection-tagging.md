# Block 024 — Add collection tagging

- Phase: Phase 3 — Ingestion Foundation
- Block ID: `024`

---

- Timebox: 15 minutes
- Goal: Separate legacy archive from current household data.
- LLM instructions:
  1. Support inbox subfolders: `legacy_emails`, `legacy_documents`, `legacy_photos`, `legacy_contacts`, `household_documents`, `household_photos`, `receipts`.
  2. Infer collection from folder name.
  3. Store collection in `files` and later in chunks.
  4. Default unknown folders to `household_documents`.
- Artifacts:
  - Collection inference logic
- Done when:
  - Files from different folders receive different collections.

---
