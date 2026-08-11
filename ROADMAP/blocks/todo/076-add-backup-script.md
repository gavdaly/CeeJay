# Block 076 — Add backup script

- Phase: Phase 10 — Automation, Testing, and Hardening
- Block ID: `076`

---

- Timebox: 15 minutes
- Goal: Protect irreplaceable family data.
- LLM instructions:
  1. Create `scripts/backup.sh`.
  2. Back up `data/db`, `data/originals`, `data/receipts`, `config`, and Docker compose files.
  3. Use timestamped archive.
  4. Document off-machine backup requirement.
- Artifacts:
  - Backup script
  - Backup docs
- Done when:
  - One command creates a backup archive.
