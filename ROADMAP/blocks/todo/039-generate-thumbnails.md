# Block 039 — Generate thumbnails

- Phase: Phase 6 — Photo Metadata and Vision Pipeline
- Block ID: `039`

---

- Timebox: 15 minutes
- Goal: Create small images for dashboard display.
- LLM instructions:
  1. Generate JPEG thumbnails under `data/thumbnails`.
  2. Use a reasonable size such as 512px on the long edge.
  3. Store thumbnail path in `photos`.
  4. Do not overwrite originals.
- Artifacts:
  - Thumbnail generator
- Done when:
  - Imported photos have thumbnails.
