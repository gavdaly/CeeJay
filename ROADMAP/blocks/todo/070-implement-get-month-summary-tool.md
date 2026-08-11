# Block 070 — Implement `get_month_summary` tool

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `070`

---

- Timebox: 15 minutes
- Goal: Provide simple monthly finance summary.
- LLM instructions:
  1. Accept month in `YYYY-MM` format.
  2. Query Firefly III transactions for that month.
  3. Group by category if possible.
  4. Return total income, expenses, and category totals.
- Artifacts:
  - Monthly summary tool
- Done when:
  - MCP call returns a readable monthly summary.
