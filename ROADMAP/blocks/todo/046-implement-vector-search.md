# Block 046 — Implement vector search

- Phase: Phase 7 — Search and RAG API
- Block ID: `046`

---

- Timebox: 15 minutes
- Goal: Provide semantic search.
- LLM instructions:
  1. Embed the user's query.
  2. Search vector store for top K matches.
  3. Return metadata and score.
  4. Support collection filtering.
- Artifacts:
  - Vector search service
- Done when:
  - Semantic queries return relevant chunks.
