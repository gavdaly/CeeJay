# Block 062 — Build Firefly III HTTP client

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `062`

---

- Timebox: 15 minutes
- Goal: Allow Rust to call Firefly III API.
- LLM instructions:
  1. Add reqwest client.
  2. Read base URL and token from environment/config.
  3. Implement authenticated GET request helper.
  4. Add error handling for 401/403/timeout.
- Artifacts:
  - Firefly client module
- Done when:
  - Client can call a simple Firefly III endpoint or produce a clear auth error.
