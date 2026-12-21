# Getting Started

> How to clone, configure and run MiTeVe-Desktop.

---

## Clone the repository

```bash
git clone https://github.com/sh4dow18/miteve-desktop.git
cd miteve-desktop
```

Switch to the development branch:

```bash
git checkout develop
```

---

## Install dependencies

```bash
npm ci
```

> CI always uses `npm ci` (not `npm install`) for reproducible builds. `npm install` works locally.

---

## Configure connections and secrets

There is no frontend `.env.local`. Config lives in the Rust core
(`src-tauri/src/services/config.rs`, per-user local config file + env overrides):

| Key (Rust core config) | Where it is used |
| ---------------------- | ---------------- |
| `api.base-url` | `miteve-api` requests (suggestions list, login, final upload) |
| `tmdb.api-key` | TMDB metadata in the local pipeline (`src-tauri/src/services/tmdb.rs`) — Rust only |
| `ffmpeg.work-dir` | Local pipeline work directory (defaults to lamovie's `download_dir`) |
| `upload.remote-path` | Final upload destination in `miteve-api` |

```text
# Local config / .env placeholders only (never committed)
api.base-url=https://<miteve-api-host>
tmdb.api-key=<your_tmdb_key>
```

> Real `.env` files and local config overrides are gitignored. See skill `conn-secrets`.
> The JWT is stored in the OS keychain/stronghold, never in the frontend or the repo.
> `ffmpeg`, `ffprobe` and `unrar` are resolved from config or PATH.

---

## Run the application

```bash
npm run tauri dev
```

Opens the desktop window (Tauri runs the Vite dev server on `http://localhost:1420`).
Frontend only, without the Tauri window:

```bash
npm run dev
```

Other commands:

| Command | Purpose |
| ------- | ------- |
| `npm run dev` | Vite frontend only (`http://localhost:1420`) |
| `npm run tauri dev` | Full desktop app (Vite + Rust) |
| `npm run build` | TypeScript check + Vite build (same as CI) |
| `npm run tauri build` | Native installers (`.msi`/`.exe` on Windows, `.deb`/`.AppImage` on Linux) |
| `cargo check --manifest-path src-tauri/Cargo.toml` | Rust check (same as CI) |
| `cargo fmt --manifest-path src-tauri/Cargo.toml` | Rust formatting |
| `cargo clippy --manifest-path src-tauri/Cargo.toml` | Rust lints |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Rust unit/integration tests |

---

## Project structure

```text
src/
├── main.tsx                 # React entry point
├── App.tsx                  # App shell ("Solicitar contenido" tab)
├── features/                # UI features, one folder per feature
│   ├── suggest-content/     # paginated suggestions from miteve-api
│   ├── obtain-content/      # local pipeline status and jobs
│   └── login/               # admin session
└── shared/                  # shared UI, Tauri command client, config, utilities
    ├── api/                 # miteve-api HTTP client (Rust-side fetch)
    ├── ipc/                 # Tauri command/event wrappers and types
    ├── lib/                 # errors, messages, helpers
    ├── styles/              # Tailwind v4 theme tokens
    └── ui/                  # shared UI primitives
src-tauri/
├── src/
│   ├── main.rs              # only starts run()
│   ├── lib.rs               # plugins + invoke_handler registration
│   ├── commands/            # #[tauri::command] handlers (thin layer)
│   └── services/            # miteve-api client + local retrieval pipeline
├── capabilities/default.json
├── Cargo.toml
└── tauri.conf.json
```

> Planned structure; see `AGENTS.md`. The current scaffold has the demo `greet` command in
> `src-tauri/src/lib.rs`; product commands go in `src-tauri/src/commands/`.

### Layer rule

```text
React (features) → invoke → commands → services
```

- `features/` may import from `shared/`; `shared/` never imports from `features/`.
- `commands/` validate input, delegate to one service and map errors. No business logic,
  HTTP, filesystem or ffmpeg directly in commands.
- `services/` hold the Rust logic and never depend on Tauri `State`/`Window`.
- HTTP (`suggestions`/`upload`) and local processing stay in Rust.
- Barrels (`index.ts` / `mod.rs`) for clean imports.

See skills `tauri-ipc`, `srp-audit`, `local-media-pipeline`.

---

## Key wiring (read before changing)

- `src-tauri/src/lib.rs` registers plugins and `invoke_handler`; `src-tauri/src/main.rs` only starts `run()`.
- Capabilities live in `src-tauri/capabilities/default.json`; keep permissions minimal.
- React calls Rust only through `invoke`; job progress arrives as events
  (`pipeline://progress`, `pipeline://log`, `pipeline://done`), not polling.
- `miteve-api` only provides suggestions and upload; everything else (scrape, download,
  unrar, ffmpeg transcode 1080p/360p, DASH packaging, verify) runs locally.
- No local database, streaming, or player: stay inside the "Solicitar contenido" tab.
- Visible UI text in Spanish; code, docs, issues, PRs and commits in English.

---

## Verify it works

1. `npm run tauri dev` opens the desktop window (`http://localhost:1420` for the frontend)
2. The "Solicitar contenido" tab renders
3. `npm run build` passes
4. `cargo check --manifest-path src-tauri/Cargo.toml` passes
5. No errors in the dev console or Rust output

---

## Common startup issues

| Problem | Solution |
| ------- | -------- |
| `npm ci` fails | Delete `node_modules` and retry; verify Node 24 + npm 11 |
| Linux build fails (`webkit2gtk`, `glib`, `pkg-config`) | Install the Tauri Linux dependencies from [Requirements](01-requirements.md) |
| Windows build fails (`link.exe` not found) | Install MSVC Build Tools (C++ workload) and restart the terminal |
| Blank window / WebView2 error on Windows | Install Microsoft Edge WebView2 Runtime |
| Port 1420 in use | Stop other Vite/Tauri dev processes (`devUrl` is `http://localhost:1420`) |
| `cargo check` fails | Read the Rust error; run `cargo fmt`; check `src-tauri/Cargo.toml` |
| Pipeline step fails | Check `ffmpeg`/`ffprobe`/`unrar` in PATH or config and `ffmpeg.work-dir` |
| API calls fail with 401 | Log in again; the JWT lives in keychain/stronghold and may have expired |
