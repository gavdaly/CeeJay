# Block 021 — Detect MIME type and file kind

- Phase: Phase 3 — Ingestion Foundation
- Block ID: `021`

---

- Timebox: 15 minutes
- Goal: Classify files before parsing.
- LLM instructions:
  1. Use MIME detection crate or extension fallback.
  2. Map files to kinds: `document`, `photo`, `email`, `contact`, `unknown`.
  3. Store detected kind in memory and later in DB.
  4. Log unknown types.
- Artifacts:
  - File classification module
- Done when:
  - Sample files are classified correctly.
