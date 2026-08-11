# Block 029 — Implement chunking service

- Phase: Phase 4 — Document Ingestion
- Block ID: `029`

---

- Timebox: 15 minutes
- Goal: Split long text into embeddable chunks.
- LLM instructions:
  1. Create chunking function.
  2. Use about 700 tokens or 2500 characters as MVP target.
  3. Add overlap of about 100 characters.
  4. Preserve source metadata in chunk struct.
  5. Store chunks in `chunks` table.
- Artifacts:
  - Chunking module
- Done when:
  - A long document produces multiple chunk records.
