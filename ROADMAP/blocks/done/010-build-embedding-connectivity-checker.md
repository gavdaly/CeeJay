# Block 010 — Build embedding connectivity checker

- Phase: Phase 1 — Local Services and Model Connectivity
- Block ID: `010`

---

- Timebox: 15 minutes
- Goal: Verify that embedding model calls work.
- LLM instructions:
  1. Add an `embed_text` function in `brain-core`.
  2. Use the configured embedding model.
  3. Add a doctor subcommand: `check-embedding`.
  4. Print embedding dimension and latency.
- Artifacts:
  - Embedding client function
  - Doctor subcommand
- Done when:
  - A test phrase returns an embedding vector.
