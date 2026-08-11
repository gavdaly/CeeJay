# Block 007 — Create Docker Compose skeleton

- Phase: Phase 1 — Local Services and Model Connectivity
- Block ID: `007`

---

- Timebox: 15 minutes
- Goal: Add Docker Compose for non-Rust services.
- LLM instructions:
  1. Create `docker/docker-compose.yml`.
  2. Add services for Ollama and Firefly III.
  3. Add Postgres for Firefly III if needed.
  4. Use local volumes for persistent data.
  5. Document that Ollama may need GPU passthrough or host install instead.
- Artifacts:
  - `docker/docker-compose.yml`
- Done when:
  - The compose file is syntactically valid.
