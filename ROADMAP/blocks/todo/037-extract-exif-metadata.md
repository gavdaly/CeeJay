# Block 037 — Extract EXIF metadata

- Phase: Phase 6 — Photo Metadata and Vision Pipeline
- Block ID: `037`

---

- Timebox: 15 minutes
- Goal: Extract photo metadata separately from vision models.
- LLM instructions:
  1. Add EXIF reading crate or sidecar tool.
  2. Extract date taken, camera make, camera model, GPS latitude/longitude if present.
  3. Store raw EXIF as JSON in `photos.exif_json`.
  4. Do not rely on vision model for this step.
- Artifacts:
  - EXIF extraction module
- Done when:
  - A JPEG with EXIF produces metadata fields.
