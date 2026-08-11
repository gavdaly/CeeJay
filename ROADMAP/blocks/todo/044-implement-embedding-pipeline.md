# Block 044 — Implement embedding pipeline

- Phase: Phase 7 — Search and RAG API
- Block ID: `044`

---

- Timebox: 15 minutes
- Goal: Embed chunks from documents, emails, contacts, and photos.
- LLM instructions:
  1. Create a batch embedding service.
  2. Read chunks not yet embedded.
  3. Call embedding model.
  4. Store vector and metadata.
  5. Mark chunk as embedded.
- Artifacts:
  - Embedding pipeline
- Done when:
  - Newly imported content receives embeddings.
