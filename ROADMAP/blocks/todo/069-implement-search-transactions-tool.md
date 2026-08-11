# Block 069 — Implement `search_transactions` tool

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `069`

---

- Timebox: 15 minutes
- Goal: Search financial records via MCP.
- LLM instructions:
  1. Accept query text, start date, end date.
  2. Query Firefly III API if possible.
  3. Also search local receipt OCR text.
  4. Return combined results with source labels.
- Artifacts:
  - Transaction search tool
- Done when:
  - A query returns transactions and/or receipts.
