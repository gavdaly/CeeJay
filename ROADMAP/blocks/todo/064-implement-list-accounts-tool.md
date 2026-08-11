# Block 064 — Implement `list_accounts` tool

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `064`

---

- Timebox: 15 minutes
- Goal: Read accounts from Firefly III.
- LLM instructions:
  1. Call Firefly III accounts endpoint.
  2. Return simplified account list: ID, name, type, balance if available.
  3. Handle API errors gracefully.
- Artifacts:
  - Account list tool
- Done when:
  - MCP call returns account data or clear setup error.
