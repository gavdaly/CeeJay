# Block 048 — Create Axum API skeleton

- Phase: Phase 7 — Search and RAG API
- Block ID: `048`

---

- Timebox: 15 minutes
- Goal: Start the HTTP API.
- LLM instructions:
  1. Add binary `brain-api`.
  2. Create Axum server with routes: `/health`, `/api/search`, `/api/chat`.
  3. Load config and initialize database.
  4. Add tracing middleware.
- Artifacts:
  - API server skeleton
- Done when:
  - `/health` returns OK.
