# Block 045 — Implement keyword search

- Phase: Phase 7 — Search and RAG API
- Block ID: `045`

---

- Timebox: 15 minutes
- Goal: Provide FTS5 search endpoint logic.
- LLM instructions:
  1. Add `search_fts(query, collection, limit)`.
  2. Return source type, source ID, snippet, and score.
  3. Support filtering by collection.
  4. Add unit or integration test.
- Artifacts:
  - Keyword search service
- Done when:
  - Exact keyword queries return relevant rows.
