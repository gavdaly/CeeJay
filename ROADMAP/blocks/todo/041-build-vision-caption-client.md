# Block 041 — Build vision caption client

- Phase: Phase 6 — Photo Metadata and Vision Pipeline
- Block ID: `041`

---

- Timebox: 15 minutes
- Goal: Call Moondream/LLaVA to caption images.
- LLM instructions:
  1. Implement `caption_image(image_path)`.
  2. Send image bytes or base64 to local vision model.
  3. Use a factual prompt that forbids inventing names or locations.
  4. Store result in `photos.vision_caption`.
  5. If vision model unavailable, mark `needs_caption`.
- Artifacts:
  - Vision caption client
- Done when:
  - A sample image receives a caption or a clear fallback flag.
