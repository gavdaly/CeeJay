# Block 042 — Compose searchable photo text

- Phase: Phase 6 — Photo Metadata and Vision Pipeline
- Block ID: `042`

---

- Timebox: 15 minutes
- Goal: Combine metadata, OCR, and caption into one searchable record.
- LLM instructions:
  1. Build text from filename, date, location, camera, OCR, caption, and user tags.
  2. Clearly separate AI-generated caption from extracted metadata.
  3. Insert into FTS5.
  4. Prepare text for embedding.
- Artifacts:
  - Photo search text composer
- Done when:
  - A photo can be found by caption, date, filename, or OCR text.
