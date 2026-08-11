# Block 040 — Add OCR sidecar for images

- Phase: Phase 6 — Photo Metadata and Vision Pipeline
- Block ID: `040`

---

- Timebox: 15 minutes
- Goal: Extract visible text from images.
- LLM instructions:
  1. Use Tesseract CLI as sidecar.
  2. OCR JPEG/PNG derivatives.
  3. Store result in `photos.ocr_text`.
  4. If Tesseract is missing, mark image `needs_ocr` and continue.
- Artifacts:
  - OCR module
- Done when:
  - An image with visible text produces OCR text or a clear flag.
