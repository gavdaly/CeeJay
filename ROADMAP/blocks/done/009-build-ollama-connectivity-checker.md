# Block 009 — Build Ollama connectivity checker

- Phase: Phase 1 — Local Services and Model Connectivity
- Block ID: `009`

---

- Timebox: 15 minutes
- Goal: Verify the Rust app can reach the local model server.
- LLM instructions:
  1. Add a `brain-core` client for Ollama HTTP API.
  2. Implement a `ping` or `list models` call.
  3. Add a CLI command: `cargo run --bin brain-doctor -- check-ollama`.
  4. Print clear errors if Ollama is unreachable.
- Artifacts:
  - Ollama client
  - Updated doctor command
- Done when:
  - The app can detect whether Ollama is running.
