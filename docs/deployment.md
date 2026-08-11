# Deployment Guide

Family Brain is a private, self-hosted household second brain. This guide covers
deploying the stack using the Docker images published to the **GitHub Container
Registry (GHCR)**.

Deployed stack:

| Service            | Image                                                        | Purpose                              |
| ------------------ | ------------------------------------------------------------ | ------------------------------------ |
| Dashboard          | `ghcr.io/gavdaly/ceejay/brain-web`                            | Web UI (HTMX) on port `8080`        |
| Ingest watcher     | `ghcr.io/gavdaly/ceejay/brain-ingest`                         | Watches `data/inbox` and indexes    |
| API                | `ghcr.io/gavdaly/ceejay/brain-api`                            | Backend API                         |
| MCP accounting     | `ghcr.io/gavdaly/ceejay/brain-mcp-accounting`                 | Firefly III integration             |
| Ollama             | `ollama/ollama` (from Docker Hub)                             | Local LLM / vision / embeddings     |
| Firefly III        | `fireflyiii/core` + `postgres` (from Docker Hub)              | Household accounting (optional)     |

---

## 1. Prerequisites

- Docker Engine with the Compose plugin (or Podman with `podman compose`).
- Git.
- Ollama with the models pulled — see [`docs/models.md`](models.md).

---

## 2. Build & publish images (maintainers)

Images are built and pushed to GHCR by the workflow
`.github/workflows/docker-publish.yml`:

- On every push to `main` → `latest` and `sha-<short-sha>` tags.
- On every `v*` tag → semver tags (`1.2.3`, `1.2`) plus `latest`.
- Manually, via **Actions → "Build and publish Docker images to GHCR"**.

One image is published per binary (`brain-web`, `brain-api`, `brain-ingest`,
`brain-mcp-accounting`).

---

## 3. Get access to the images

By default GHCR packages inherit the repository's visibility (private). On the
deploy host, log in with a personal access token that has the `read:packages`
scope:

```bash
echo <GITHUB_PAT> | docker login ghcr.io -u <your-github-username> --password-stdin
```

If the packages are made public, no login is required to pull them.

---

## 4. Get the code and configure

```bash
git clone git@github.com:gavdaly/CeeJay.git
cd family-brain

cp .env.example .env.local
```

Edit `.env.local` and set at least `APP_ENV=production` and your Firefly token
(`FIREFLY_API_TOKEN`) if you use the accounting integration. Never commit this
file (it is git-ignored).

The containers ship with `config/default.toml`; runtime overrides come from
environment variables:

| Variable              | Purpose                                |
| --------------------- | -------------------------------------- |
| `APP_HOST`            | Bind address (containers use `0.0.0.0`) |
| `APP_PORT`            | Web port (default `8080`)              |
| `APP_ENV`             | `development` / `production`           |
| `OLLAMA_BASE_URL`     | Ollama endpoint                        |
| `FIREFLY_URL`         | Firefly III base URL                   |
| `FIREFLY_API_TOKEN`   | Firefly III personal access token      |

---

## 5. Start the stack

Start Ollama, Firefly III, and the ingest watcher:

```bash
docker compose -f docker/docker-compose.yml up -d
```

This launches:

- `ollama` — on `localhost:11434`.
- `firefly_db` + `firefly_app` — Firefly III on `localhost:8081` (see
  [`docs/firefly.md`](firefly.md) for first-run setup).
- `brain_ingest` — runs `brain-ingest watch`, scanning `data/inbox` once at
  startup, then ingesting new files as they appear (poll fallback every 30 s).

The ingest container creates the SQLite database (`data/db/brain.sqlite`) on
first start and indexes everything already present in `data/inbox`.

---

## 6. Run the dashboard

The web dashboard is not part of the compose file, so run it directly:

```bash
docker run -d --name family-brain-web \
  --restart unless-stopped \
  -p 8080:8080 \
  -v "$(pwd)/data:/app/data" \
  --env-file .env.local \
  ghcr.io/gavdaly/ceejay/brain-web:latest
```

Open <http://localhost:8080>.

---

## 7. Data directory

`data/` is bind-mounted into every Family Brain container (`/app/data`) and
holds all persistent state:

| Path                  | Contents                                        |
| --------------------- | ----------------------------------------------- |
| `data/inbox/`         | Drop files here to ingest                       |
| `data/originals/`     | Deduplicated copies of every ingested file      |
| `data/db/`            | SQLite database + ingestion reports             |
| `data/thumbnails/`    | Image thumbnails (future)                       |
| `data/receipts/`      | Receipt storage (future)                        |

Permissions: images run as the unprivileged `appuser` (UID `10001`). The
container entrypoint (`docker/entrypoint.sh`) creates the data subdirectories
and re-owns a mounted `data` dir so a host bind mount works out of the box. On
Linux, note that the mounted directory's ownership will become `10001:10001`.

---

## 8. Usage

1. Drop documents (`.pdf`, `.docx`, `.txt`, `.md`, `.csv`, `.json`), emails
   (`.eml`), contacts (`.vcf`), or photos into `data/inbox/`.
2. The watcher ingests them within the poll interval (default 30 s).
3. Search the results on the dashboard at <http://localhost:8080>.

Watch the ingest logs:

```bash
docker compose -f docker/docker-compose.yml logs -f brain_ingest
```

Run a one-off manual scan (also retries files whose parse previously failed):

```bash
docker compose -f docker/docker-compose.yml run --rm brain_ingest scan
docker compose -f docker/docker-compose.yml run --rm brain_ingest scan --dry-run
```

---

## 9. Verification

```bash
docker compose -f docker/docker-compose.yml ps

# Dashboard responds
curl -s -o /dev/null -w "%{http_code}\n" http://localhost:8080    # 200

# Ingest report written by the last scan
cat data/db/last-ingest-report.json
```

---

## 10. Updating

```bash
docker compose -f docker/docker-compose.yml pull
docker compose -f docker/docker-compose.yml up -d

docker pull ghcr.io/gavdaly/ceejay/brain-web:latest
docker rm -f family-brain-web && docker run -d --name family-brain-web \
  -p 8080:8080 -v "$(pwd)/data:/app/data" --env-file .env.local \
  ghcr.io/gavdaly/ceejay/brain-web:latest
```

---

## 11. Troubleshooting

- **Nothing gets ingested** — check the watcher is running and the poll
  interval. On macOS and network-mounted volumes, filesystem notify events do
  not reach the container, so ingestion follows the 30 s poll. Lower it with
  `command: ["watch", "--poll-seconds", "5"]`.
- **Permission denied on `data/`** — ensure the host directory is writable by
  UID `10001`, or run `sudo chown -R 10001:10001 data` before starting.
- **Ollama not reachable from containers** — set `OLLAMA_BASE_URL` to
  `http://ollama:11434` inside compose, or run Ollama on the host.
- **Model connectivity / missing models** — see [`docs/models.md`](models.md)
  and run `cargo run --bin brain-doctor -- check-ollama`.
