# Block 061 — Define accounting MCP tools

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `061`

---

- Timebox: 15 minutes
- Goal: Declare tools exposed by the MCP server.
- LLM instructions:
  1. Define tools: `health_check`, `list_accounts`, `list_categories`, `create_transaction`, `attach_receipt_image`, `search_transactions`, `get_month_summary`.
  2. Document input schemas.
  3. Store tool definitions in code or JSON.
- Artifacts:
  - Tool catalog
- Done when:
  - MCP tool list is explicit.
