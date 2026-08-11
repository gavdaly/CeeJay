# Block 047 — Implement hybrid search

- Phase: Phase 7 — Search and RAG API
- Block ID: `047`

---

- Timebox: 15 minutes
- Goal: Combine keyword and vector results.
- LLM instructions:
  1. Run FTS5 and vector search.
  2. Merge results using simple reciprocal rank fusion or weighted scoring.
  3. Remove duplicates by source chunk ID.
  4. Return top N with citations.
- Artifacts:
  - Hybrid search service
- Done when:
  - Search results are better than either method alone.
