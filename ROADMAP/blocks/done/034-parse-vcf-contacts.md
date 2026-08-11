# Block 034 — Parse VCF contacts

- Phase: Phase 5 — Email and Contact Ingestion
- Block ID: `034`

---

- Timebox: 15 minutes
- Goal: Import contacts from `.vcf` files.
- LLM instructions:
  1. Parse VCF entries.
  2. Extract name, emails, phone numbers, organization, notes.
  3. Store in `contacts` table.
  4. If parsing is difficult, store raw VCF text and mark `needs_parser_upgrade`.
- Artifacts:
  - Contact parser
- Done when:
  - A sample contact file is imported.
