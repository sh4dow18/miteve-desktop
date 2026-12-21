# AGENTS.md — miteve-desktop

MiTeVe desktop app: Tauri 2 (Rust core) + Vite + React 19 + TypeScript + Tailwind v4. Node 24 + npm 11; Rust stable (MSVC on Windows). Product: the "Solicitar contenido" tab of the MiteVe admin panel (suggestions from `miteve-api` + local content retrieval pipeline).

## Commands

- Install: `npm ci` (or `npm install`). Frontend-only dev: `npm run dev` (Vite on `:1420`).
- Desktop dev: `npm run tauri dev`. Frontend build: `npm run build` (`tsc && vite build`). Package: `npm run tauri build`.
- Rust: `cargo check --manifest-path src-tauri/Cargo.toml`; `cargo fmt --manifest-path src-tauri/Cargo.toml`; `cargo clippy --manifest-path src-tauri/Cargo.toml`.
- Gate before PR: `npm run build` + `cargo check --manifest-path src-tauri/Cargo.toml`.

## Scope (real; do not invent endpoints)

- `miteve-api` only provides suggestions and upload; everything else is the local content retrieval pipeline running on the user's machine.
- No local database, streaming, or player: do not add features outside the "Solicitar contenido" tab.

## Wiring (planned architecture — not created in the scaffold yet)

- `src/features/<feature>/` — UI features (content requests, suggestions, pipeline status), one folder per feature.
- `src/shared/` — shared UI components, Tauri command client, config, and utilities.
- `src-tauri/src/commands/` — `#[tauri::command]` handlers exposed to the window; thin layer over services.
- `src-tauri/src/services/` — Rust logic: `miteve-api` client (suggestions + upload) and the local retrieval pipeline.
- `src-tauri/src/lib.rs` registers plugins and `invoke_handler`; `src-tauri/src/main.rs` only starts `run()`.
- Capabilities live in `src-tauri/capabilities/default.json`; keep permissions minimal.
- Layer rule: React -> `invoke` -> commands -> services. HTTP (suggestions/upload) and local processing stay in Rust.
- Config/secrets: real `.env*` files stay outside the repo (gitignored); never hardcode hosts, tokens, or credentials.

## Conventions

- Visible UI text in Spanish; code, branches, commits, PRs, issues, and docs in English.
- Issues: always written fully in English; title format `<emoji> <short English title>`.
- Styling with Tailwind v4 (tokens centralized; not installed in `package.json` yet) over the existing CSS files.
- Rust: return `Result<T, String>` (serializable error message) from commands; no `unwrap()`/`expect()` in service logic; map errors to clear messages.
- Current state: Vite + React + Tauri scaffold with the demo `greet` command; replace it with product commands in `src-tauri/src/commands`.

## Git guardrails (CI blocks violations)

- Branch from `develop`: `Type/<issue>-short-description`, types `Feature|Fix|Refactor|Docs` (capitalized). Exempt: `main`, `develop`, `release/*`, `hotfix/*`.
- Commit: `#<issue> <type>(<scope>): <desc>` in lowercase English, types `feat|fix|refactor|docs|style|test|chore`, scope mandatory. The `#` matches the branch; `Docs/*` only accepts `docs:`.
- PR: title exactly the branch name (checkpoints `develop -> main` and `main -> release/*` exempt); base `develop`; body in English per `pr-description`. Merges: `develop` 1 approval; `main`/`release/*` 2. Auto-assign requests reviewer `sh4dow18`.
- CI: `.github/workflows/ci.yml` (Node 24, `npm ci`, `npm run build`, `cargo check`, unsigned), `branch-lint.yml`, `commitlint.yml`, `auto-assign.yml`.

## Versioning and release

- Version only on `release/X.Y.Z`/`hotfix/*`: same `X.Y.Z` in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml` (+ refreshed `Cargo.lock`).
- Tags/releases `vX.Y.Z` from the GitHub UI or `gh release create` on `release/X.Y.Z`, never local `git tag`. Installers: Windows `.msi`/`.exe`, Linux `.deb`/`.AppImage`, unsigned. See `release`.
