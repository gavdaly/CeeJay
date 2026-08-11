# Block 063 — Implement `health_check` tool

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `063`

---

- Timebox: 15 minutes
- Goal: Verify MCP server and accounting connection.
- LLM instructions:
  1. Return MCP server status.
  2. Check config presence.
  3. Optionally ping Firefly III.
  4. Do not expose secrets in output.
- Artifacts:
  - Health tool
- Done when:
  - MCP client can call health check.
