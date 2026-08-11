# Block 022 — Create file registration pipeline

- Phase: Phase 3 — Ingestion Foundation
- Block ID: `022`

---

- Timebox: 15 minutes
- Goal: Create a database record for each discovered file.
- LLM instructions:
  1. For each file, compute hash.
  2. Insert into `files` table if new.
  3. Record original path, stored path, MIME type, file kind, import time, and collection.
  4. Return file ID for downstream parsers.
- Artifacts:
  - File registration service
- Done when:
  - Scanned files appear in `files` table.
