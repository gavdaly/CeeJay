# Block 001 — Initialize repository and status tracking

- Phase: Phase 0 — Project Control and Skeleton
- Block ID: `001`

---

- Timebox: 15 minutes
- Goal: Create the project root, README, status file, and git repository.
- LLM instructions:
  1. Create a folder named `family-brain`.
  2. Initialize a git repository if git is available.
  3. Create `README.md`, `STATUS.md`, `DECISIONS.md`, and `.gitignore`.
  4. Ignore `data/`, `.env`, `.env.local`, `target/`, and local secrets.
  5. Add a short project description to `README.md`.
- Artifacts:
  - `README.md`
  - `STATUS.md`
  - `DECISIONS.md`
  - `.gitignore`
- Done when:
  - Repository exists.
  - Status file exists.
  - Sensitive directories/files are ignored.
