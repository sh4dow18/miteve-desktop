# Connections

> How MiTeVe-Desktop resolves hosts and credentials (Rust core config + keychain/stronghold; no SQL).

---

## Configuration source

All hosts and secrets come from the Rust core config (`src-tauri/src/services/config.rs`: per-user
local config file + env overrides). There is no frontend `.env.local`. Never commit real
credentials and never hardcode hosts or tokens in `src/` or `src-tauri/`.

| Key (Rust core config) | Example | Purpose |
| ---------------------- | ------- | ------- |
| `api.base-url` | `http://localhost:8080` (local) | `miteve-api` base URL: suggestions list, login and final upload only |
| `api.timeout-seconds` | `30` | API timeout |
| `tmdb.api-key` | `***` | TMDB key; Rust core only, never sent to the frontend |
| `lamovie.base-url`, `lamovie.fast-api`, `lamovie.la.*` | — | Scrape source bases |
| `*.enabled` (e.g. `JKANIME_ENABLED`) | `true` / `false` | Provider flags toggled via env |
| `ffmpeg.work-dir` | lamovie `download_dir` | Local pipeline work directory |
| `ffmpeg.timeout-minutes` | `120` | Transcode timeout |
| `upload.remote-path` | `/...` | Logical upload destination in `miteve-api` |
| `upload.timeout-minutes` | `30` | Upload timeout |

- Config file order is contract: `api` → `tmdb`/`lamovie` → anime fallbacks → `ffmpeg`/`archive`/`upload` → timeouts.
- Naming: config keys `lowercase.dot`; env overrides `UPPER_SNAKE`; `${VAR:default}` placeholders with safe non-secret defaults only.

---

## Credentials

- **JWT**: returned in the login response `Authorization` header; stored in the OS keychain/stronghold
  (`miteve_token`) via `save_token` and read via `get_token` only by the HTTP wrapper. Never in config,
  `localStorage`, plain files, logs or frontend state.
- **TMDB key**: lives only in the Rust core config (`tmdb.api-key` / env). Never in `VITE_*`,
  `import.meta.env`, IPC responses or `dist/`.
- **`.env*`**: only `.env.example` may be committed; real `.env*` files are gitignored.
- Redact in logs: `Authorization: Bearer ***`, `api_key=***`.

---

## Rules

- If a connection fails, check `api.base-url` (host/firewall) and credentials before changing code.
- New keys go in their config section; see `conn-secrets`, `api-client-auth`, `auth-server`, `tmdb-client`.

See [Getting Started](02-getting-started.md) and [FAQ](21-faq.md).
