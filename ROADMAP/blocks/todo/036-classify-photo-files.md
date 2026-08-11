# Block 036 — Classify photo files

- Phase: Phase 6 — Photo Metadata and Vision Pipeline
- Block ID: `036`

---

- Timebox: 15 minutes
- Goal: Identify image files for special processing.
- LLM instructions:
  1. Support `.jpg`, `.jpeg`, `.png`, `.heic`, and `.heif` if possible.
  2. Store image kind in `files`.
  3. Create `photos` row when image is detected.
  4. Log unsupported image types.
- Artifacts:
  - Photo classification logic
- Done when:
  - Image files create photo records.
