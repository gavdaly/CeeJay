# Block 051 — Implement `/api/chat` with citations

- Phase: Phase 7 — Search and RAG API
- Block ID: `051`

---

- Timebox: 15 minutes
- Goal: Create RAG chat endpoint.
- LLM instructions:
  1. Accept user message and optional collection filter.
  2. Retrieve context using hybrid search.
  3. Build a system prompt that forbids inventing memories.
  4. Return answer plus source citations.
  5. Store chat message in database.
- Artifacts:
  - Chat endpoint
- Done when:
  - Chat returns an answer with sources when relevant context exists.
