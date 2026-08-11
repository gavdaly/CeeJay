# Block 052 — Add citation model

- Phase: Phase 7 — Search and RAG API
- Block ID: `052`

---

- Timebox: 15 minutes
- Goal: Standardize source references.
- LLM instructions:
  1. Create `Citation` struct with source type, title, date, path, collection, and snippet.
  2. Use it in chat and search responses.
  3. Ensure original file path is available.
  4. Distinguish AI-generated text from extracted text.
- Artifacts:
  - Citation types
- Done when:
  - API responses include consistent citations.

---
