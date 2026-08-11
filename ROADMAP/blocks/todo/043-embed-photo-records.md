# Block 043 — Embed photo records

- Phase: Phase 6 — Photo Metadata and Vision Pipeline
- Block ID: `043`

---

- Timebox: 15 minutes
- Goal: Make photos semantically searchable.
- LLM instructions:
  1. Embed the composed photo text.
  2. Store embedding in vector store.
  3. Include metadata: `source_type=photo`, file ID, collection, date.
  4. Do not embed the raw image in MVP.
- Artifacts:
  - Photo embedding pipeline
- Done when:
  - Semantic search can return a photo from a natural-language query.

---
