# Block 060 — Create MCP accounting crate skeleton

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `060`

---

- Timebox: 15 minutes
- Goal: Start the MCP server crate.
- LLM instructions:
  1. Add binary `brain-mcp-accounting`.
  2. Use stdio JSON-RPC or Rust MCP SDK.
  3. Implement MCP initialize handshake stub.
  4. Add config loading for Firefly III URL and token environment variable.
- Artifacts:
  - MCP server skeleton
- Done when:
  - Binary starts and logs ready state.
