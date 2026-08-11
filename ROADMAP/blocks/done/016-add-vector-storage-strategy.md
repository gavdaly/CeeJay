# Block 016 — Add vector storage strategy

- Phase: Phase 2 — Core Database and Storage
- Block ID: `016`

---

- Timebox: 15 minutes
- Goal: Decide and scaffold MVP vector storage.
- LLM instructions:
  1. Prefer `sqlite-vec` for MVP simplicity.
  2. Create a `VectorStore` trait in `brain-core`.
  3. Define methods: `upsert`, `search`, `delete_by_source`.
  4. If `sqlite-vec` is blocked, implement fallback in-memory cosine search for tiny datasets.
  5. Record decision in `DECISIONS.md`.
- Artifacts:
  - Vector store trait
  - Decision record
- Done when:
  - Vector storage has a clear implementation path.
