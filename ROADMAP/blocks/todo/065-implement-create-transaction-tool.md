# Block 065 — Implement `create_transaction` tool

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `065`

---

- Timebox: 15 minutes
- Goal: Create a financial transaction via MCP.
- LLM instructions:
  1. Accept date, amount, description, category, account, and optional notes.
  2. Validate required fields.
  3. Call Firefly III transaction creation API.
  4. Return transaction ID and local confirmation.
- Artifacts:
  - Transaction creation tool
- Done when:
  - A test transaction can be created in Firefly III.
