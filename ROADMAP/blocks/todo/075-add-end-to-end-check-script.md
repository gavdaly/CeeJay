# Block 075 — Add end-to-end check script

- Phase: Phase 10 — Automation, Testing, and Hardening
- Block ID: `075`

---

- Timebox: 15 minutes
- Goal: Verify the system works as a whole.
- LLM instructions:
  1. Create `scripts/e2e-check.sh`.
  2. Check API health.
  3. Ingest sample data.
  4. Run search query.
  5. Run chat query if model is available.
- Artifacts:
  - E2E script
- Done when:
  - Script prints pass/fail summary.
