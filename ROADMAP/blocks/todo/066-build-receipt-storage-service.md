# Block 066 — Build receipt storage service

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `066`

---

- Timebox: 15 minutes
- Goal: Store receipt images locally.
- LLM instructions:
  1. Create receipt storage module in `brain-core` or MCP crate.
  2. Accept base64 or file path image input.
  3. Store under `data/receipts/YYYY/MM/uuid.ext`.
  4. Record receipt in SQLite `receipts` table.
- Artifacts:
  - Receipt storage service
- Done when:
  - A receipt image is saved with metadata.
