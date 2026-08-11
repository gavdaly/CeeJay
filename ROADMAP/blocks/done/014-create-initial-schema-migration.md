# Block 014 — Create initial schema migration

- Phase: Phase 2 — Core Database and Storage
- Block ID: `014`

---

- Timebox: 15 minutes
- Goal: Create core tables for files, documents, emails, photos, contacts, receipts, chunks, and chat messages.
- LLM instructions:
  1. Create `migrations/001_initial.sql`.
  2. Add tables: `files`, `documents`, `emails`, `photos`, `contacts`, `receipts`, `chunks`, `chat_messages`.
  3. Use TEXT primary keys for UUIDs.
  4. Add timestamps as TEXT ISO-8601.
  5. Run migration from Rust.
- Artifacts:
  - Initial SQL migration
- Done when:
  - Tables are created successfully.
