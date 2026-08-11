# Block 032 — Extract email attachments

- Phase: Phase 5 — Email and Contact Ingestion
- Block ID: `032`

---

- Timebox: 15 minutes
- Goal: Preserve attachments as linked files.
- LLM instructions:
  1. Extract attachments to temporary storage.
  2. Store them as original files.
  3. Link attachment file record to parent email ID.
  4. Add metadata: `source_type=email_attachment`.
  5. Queue attachments for normal document/photo ingestion.
- Artifacts:
  - Attachment extraction logic
- Done when:
  - Attachments are stored and linked to email records.
