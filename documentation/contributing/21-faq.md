# Frequently Asked Questions

> Common problems and solutions in MiTeVe-Desktop.

---

## Build and Tauri

### `npm ci` fails

Verify Node 24 + npm 11. Delete `node_modules` and retry; do not delete `package-lock.json`.

### `npm run tauri dev` fails: missing WebKit / GTK on Linux

Install the Tauri Linux dependencies from [Requirements](01-requirements.md):

```bash
sudo apt-get install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

### Windows build fails (`link.exe` not found)

Install MSVC Build Tools (C++ workload) and Rust stable, then restart the terminal.

### Blank window or WebView2 error on Windows

Install Microsoft Edge WebView2 Runtime (included in Windows 11; separate install on Windows 10).

### Port 1420 is already in use

Stop the other Vite/Tauri dev process. `devUrl` is fixed to `http://localhost:1420` and Vite runs
with `strictPort: true`. For frontend-only work use `npm run dev`.

### `cargo check` fails

Read the Rust error; run `cargo fmt --manifest-path src-tauri/Cargo.toml`; check `src-tauri/Cargo.toml`.
The gate is `npm run build` + `cargo check --manifest-path src-tauri/Cargo.toml`.

---

## Connections, database and secrets

### Where is the database? How do I back it up or migrate it?

There is no local database. Suggestions, reports and status live in `miteve-api`; DB backup and
schema migrations belong to the API/server. See [Backup](13-database-backup.md) and
[Database Migrations](14-database-migrations.md).

### Where do hosts and API keys come from?

The Rust core config (`src-tauri/src/services/config.rs`: per-user local config file + env overrides).
`api.base-url` points to `miteve-api`; `tmdb.api-key` lives only in Rust. Never hardcode hosts or
use `VITE_*` for secrets. See [Connections](12-connection-strings.md) and `conn-secrets`.

### `401` against `miteve-api`

Check `api.base-url` and log in again: the JWT is stored in the OS keychain/stronghold (`miteve_token`)
and may have expired; on 401 the wrapper calls `clear_token` and emits `auth:logged-out`. Never store
the token in `localStorage` or plain files. See `api-client-auth` and `auth-client`.

### The TMDB API key appears in the frontend or `dist/`

It must not: the key is read from the Rust core config only. Check `grep -rn "TMDB_API_KEY" src` is
empty and the key never appears in `dist/` after `npm run build`. See `tmdb-client`.

---

## Pipeline and jobs

### A pipeline job seems stuck or failed

Inspect the `pipeline://progress`, `pipeline://log` and `pipeline://done` events for the job id and the
log file `{appDataDir}/logs/job-{id}.log`. Resume skips completed steps; cancel emits `pipeline://done`
with a cancellation error and must leave no orphan ffmpeg processes. See `tauri-ipc` and
`local-media-pipeline`.

### `ffmpeg` / `unrar` not found

Install `ffmpeg`, `ffprobe` and `unrar` on `PATH` for dev (release uses the bundled sidecars) and check
`ffmpeg.work-dir`. Sidecars are invoked through `tauri-plugin-shell`, never from the webview.

### Upload fails after processing

Verify local DASH output first (`manifest.mpd`, `subs.vtt` when applicable), then retry the upload with
the same job. A report is marked `Subido` only after the upload is verified.

---

## Git and PRs

### Commit rejected for format

Use `#<issue> <type>(<scope>): <desc>` in lowercase English, with mandatory scope and the `#` matching
the branch. `Docs/*` branches only accept `docs:`. Example: `#123 feat(pipeline): add local fetch queue`.
See [Commits](06-commits.md).

### PR title mismatch or missing labels

The PR title must equal the branch name exactly (checkpoints `develop -> main` and `main -> release/*`
are exempt). `auto-assign.yml` requests `sh4dow18`, assigns the author and copies labels from the linked
issue; do not assign by hand. See [Pull Requests](07-pull-requests.md).

### CI red

Reproduce locally with `npm run build` and `cargo check --manifest-path src-tauri/Cargo.toml`. CI runs on
Ubuntu with the Tauri Linux dependencies; if it only fails in CI, install those dependencies locally to
reproduce.

---

## Versions and releases

### Version mismatch on release

The same `X.Y.Z` must be in `package.json`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`, with
`src-tauri/Cargo.lock` refreshed, and only on `release/X.Y.Z`/`hotfix/*`. See [Versioning](10-versioning.md)
and `version-tag`.

### Where are installers published? Why does Windows warn?

GitHub Releases only (no stores, no auto-update). Rename assets to the fixed names
(`miteve-desktop.msi`, `miteve-desktop-setup.exe`, `miteve-desktop.deb`, `miteve-desktop.AppImage`) and
create the release from `release/X.Y.Z` with the GitHub UI or `gh release create`, never local `git tag`.
Builds are unsigned, so SmartScreen may warn on first run. See [Deployments](15-deployments.md) and
[Certificates](16-certificates.md).

---

## Where to find help

| Resource | Where |
| -------- | ----- |
| Issues | https://github.com/sh4dow18/miteve-desktop/issues |
| Guide | [CONTRIBUTING.md](../../CONTRIBUTING.md) |
| Board | Project `Miteve Desktop` (#11, Auto-add) |
| Tauri Docs | https://tauri.app |
| Rust Docs | https://doc.rust-lang.org |
| React Docs | https://react.dev |
