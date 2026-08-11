# Firefly III Accounting Setup Guide

Family Brain integrates with [Firefly III](https://www.firefly-iii.org/) for self-hosted household accounting via the Rust MCP Accounting Server (`brain-mcp-accounting`).

---

## 1. Start Firefly III Container

Run Docker Compose to start Firefly III and its PostgreSQL database:

```bash
docker compose -f docker/docker-compose.yml up -d firefly_db firefly_app
```

Verify that Firefly III is running:

```bash
docker compose -f docker/docker-compose.yml ps
```

---

## 2. Initial Web Access & Account Setup

1. Open your browser and navigate to:
   `http://localhost:8081`
2. Create your initial admin user account (email address and password).
3. Complete the initial wizard setup (default currency, primary asset account).

---

## 3. Generate Personal Access Token (PAT)

1. Log into Firefly III at `http://localhost:8081`.
2. Click **Options** (left sidebar) -> **Profile**.
3. Select the **OAuth** tab.
4. Scroll down to the **Personal Access Tokens** section.
5. Click **Create Token**.
6. Set Name: `Family Brain MCP Server`.
7. Click **Create**.
8. Copy the generated token string immediately (it will only be displayed once).

---

## 4. Local Environment Configuration

Do **NOT** commit real tokens into Git. Store your token in `.env.local`:

```bash
# Copy template to .env.local (ignored by git)
cp .env.example .env.local
```

Edit `.env.local`:

```env
# Firefly III API Base URL
FIREFLY_URL=http://localhost:8081

# Firefly III Personal Access Token
FIREFLY_API_TOKEN=eyJ0eXAiOiJKV1QiLCJhbGciOiJSUzI1NiJ9...
```

---

## 5. Verification

Verify the MCP server configuration:

```bash
cargo run --bin brain-mcp-accounting
```
