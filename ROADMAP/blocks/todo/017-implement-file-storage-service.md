# Block 017 — Implement file storage service

- Phase: Phase 2 — Core Database and Storage
- Block ID: `017`

---

- Timebox: 15 minutes
- Goal: Safely store original files.
- LLM instructions:
  1. Add a storage service in `brain-core`.
  2. Implement `store_original(path)`.
  3. Preserve original filename in metadata but store under a stable ID path.
  4. Prevent overwriting existing files.
  5. Return stored path and checksum.
- Artifacts:
  - File storage module
- Done when:
  - A test file can be copied into originals storage.
