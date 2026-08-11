# Block 049 — Implement `/api/search`

- Phase: Phase 7 — Search and RAG API
- Block ID: `049`

---

- Timebox: 15 minutes
- Goal: Expose hybrid search over HTTP.
- LLM instructions:
  1. Accept query params: `q`, `collection`, `limit`.
  2. Return JSON results with source metadata.
  3. Include snippets.
  4. Handle empty queries gracefully.
- Artifacts:
  - Search endpoint
- Done when:
  - A curl request returns search results.
