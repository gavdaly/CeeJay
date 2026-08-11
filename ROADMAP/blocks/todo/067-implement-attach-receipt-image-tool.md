# Block 067 — Implement `attach_receipt_image` tool

- Phase: Phase 9 — Rust MCP Accounting Server
- Block ID: `067`

---

- Timebox: 15 minutes
- Goal: Attach receipt image to transaction.
- LLM instructions:
  1. Accept transaction ID and image data.
  2. Store receipt locally.
  3. Upload attachment to Firefly III if API supports it.
  4. If upload fails, keep local receipt and return partial success warning.
- Artifacts:
  - Receipt attachment tool
- Done when:
  - Receipt is stored locally and linked where possible.
