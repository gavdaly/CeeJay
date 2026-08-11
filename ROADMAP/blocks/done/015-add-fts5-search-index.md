# Block 015 — Add FTS5 search index

- Phase: Phase 2 — Core Database and Storage
- Block ID: `015`

---

- Timebox: 15 minutes
- Goal: Add keyword search support.
- LLM instructions:
  1. Add SQLite FTS5 virtual table named `search_index`.
  2. Include columns: `source_type`, `source_id`, `collection`, `title`, `body`.
  3. Add helper functions to insert and delete search rows.
  4. Document that FTS5 will be used with vector search.
- Artifacts:
  - FTS5 migration
  - Search index helpers
- Done when:
  - A test row can be inserted and queried.
