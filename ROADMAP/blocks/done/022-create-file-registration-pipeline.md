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

---

## Notes

- Added `crates/brain-core/src/registration.rs` with `register_files` batch pipeline and `file_id_by_path` lookup.
- `register_files` hashes, stores originals, and inserts into `files` only when the SHA-256 is new, reporting imported/duplicate/skipped counts.
- Returns `RegisteredFile { file_id, mime_type, file_kind }` for downstream parsers.
- `scan` command now runs the pipeline against `data/inbox` into the `household_documents` collection.
- Verified end to end: first scan imports `hello.txt` (`text/plain`, `document`); second scan reports it as a duplicate.
