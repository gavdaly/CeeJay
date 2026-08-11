# Block 023 — Add ingestion report output

- Phase: Phase 3 — Ingestion Foundation
- Block ID: `023`

---

- Timebox: 15 minutes
- Goal: Show what happened during ingestion.
- LLM instructions:
  1. Count files discovered, imported, skipped, failed.
  2. Print a summary table.
  3. Write report to `data/db/last-ingest-report.json`.
  4. Include failure reasons.
- Artifacts:
  - Ingestion report module
- Done when:
  - A scan produces a clear summary.
