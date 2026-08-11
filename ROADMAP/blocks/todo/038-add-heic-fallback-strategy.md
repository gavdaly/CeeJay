# Block 038 — Add HEIC fallback strategy

- Phase: Phase 6 — Photo Metadata and Vision Pipeline
- Block ID: `038`

---

- Timebox: 15 minutes
- Goal: Prevent iPhone HEIC files from blocking the MVP.
- LLM instructions:
  1. Detect HEIC/HEIF files.
  2. If native Rust support is not working, call sidecar tool such as `heif-convert` or `magick`.
  3. Create JPEG derivative for thumbnails and vision processing.
  4. Preserve original HEIC file unchanged.
  5. If no converter exists, mark photo as `needs_heic_support`.
- Artifacts:
  - HEIC handling module or fallback flag
- Done when:
  - HEIC files are either converted or safely flagged.
