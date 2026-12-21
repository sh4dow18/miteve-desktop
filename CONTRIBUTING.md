# Contributing to MiTeVe-Desktop

> Reference guide for the MiTeVe-Desktop team.

## What is MiTeVe-Desktop

MiTeVe desktop app built with **Tauri 2** (Rust core) and **Vite + React 19 + TypeScript + Tailwind v4**. Its scope is the **"Solicitar contenido"** tab of the MiTeVe admin panel: it consumes the **suggestions** exposed by `miteve-api` and runs a **local content retrieval pipeline** on the user's machine. The API only covers suggestions and upload; retrieval itself happens locally.

## Requirements

- Node 24 + npm 11.
- Rust stable with the platform toolchain (MSVC on Windows; `build-essential` on Linux).
- Windows: WebView2 (included in Windows 11; installable on Windows 10).
- Linux: `libwebkit2gtk-4.1-dev` and the other Tauri v2 dependencies (see `README.md`).

## Planned architecture

- `src/features/` — UI features (content requests, suggestions, pipeline status).
- `src/shared/` — shared components, Tauri command client, config, and utilities.
- `src-tauri/src/commands/` — `#[tauri::command]` handlers exposed to the window.
- `src-tauri/src/services/` — Rust logic: `miteve-api` client (suggestions and upload) and the local content retrieval pipeline.

Rule: the React UI only talks to Rust through Tauri commands; network and filesystem work lives in Rust. No secrets in the frontend or in the repo.

## How to contribute

1. Read `AGENTS.md` and the process skills in `.opencode/skills/` (`git-flow`, `pr-description`, `version-tag`, `issue-bug`, `issue-feature`, `issue-task`, `issue-flow`, `release`).
2. Flow: GitHub issue -> branch from `develop` -> implementation -> commits -> PR against `develop` -> green CI + review -> squash and merge.
3. Branches `Type/<issue>-short-description` (`Feature|Fix|Refactor|Docs`). Exempt: `main`, `develop`, `release/*`, `hotfix/*`.
4. Commits `#<issue> <type>(<scope>): <desc>` in lowercase English (`feat|fix|refactor|docs|style|test|chore`), mandatory scope; the `#` must match the branch. `Docs/*` only accepts `docs:`.
5. PR with a title exactly equal to the branch name (checkpoints `develop -> main` and `main -> release/*` are exempt), base `develop`, and body per `pr-description`. Merges: `develop` 1 approval; `main` and `release/*` 2.
6. Local checks before pushing: `npm run build` and `cargo check --manifest-path src-tauri/Cargo.toml`. CI also runs branch-lint, commitlint, and auto-assign.
7. Versions and releases: only on `release/X.Y.Z` or `hotfix/*`, syncing `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`. See `version-tag` and `release`.

## Quality

- Visible UI text in Spanish; everything else (code, docs, issues, PRs) in English.
- Never commit `node_modules/`, `dist/`, `src-tauri/target/`, real `.env*` files, or installers.
- Auto reviewer: `sh4dow18` (requested by the `auto-assign.yml` workflow; do not assign by hand).
