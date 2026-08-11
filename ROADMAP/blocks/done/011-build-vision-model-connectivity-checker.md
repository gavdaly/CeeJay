# Block 011 — Build vision model connectivity checker

- Phase: Phase 1 — Local Services and Model Connectivity
- Block ID: `011`

---

- Timebox: 15 minutes
- Goal: Verify that vision model calls work.
- LLM instructions:
  1. Add a `caption_image` function stub in `brain-core`.
  2. For this block, only test that the vision endpoint accepts a request if possible.
  3. Add a doctor subcommand: `check-vision`.
  4. If no test image exists, create a tiny placeholder image.
- Artifacts:
  - Vision client stub
  - Doctor subcommand
- Done when:
  - The app can report whether the vision model is reachable.
