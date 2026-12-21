---
name: conn-secrets
description: Use when configuring miteve-desktop connections and secrets (core Rust config, env, keychain/stronghold, TMDB key, JWT) without committing real values or exposing them to the frontend.
license: MIT
compatibility: opencode
---

# Conn Secrets — Single Responsibility: connection config only

This skill covers ONLY the Rust core config (`src-tauri/src/services/config.rs` + local config file/env) and credential storage in keychain/stronghold. It does NOT cover queries or DDL.

## Rules

- Source of truth: the Rust core config (`src-tauri/src/services/config.rs`, per-user local config file + env overrides). All hosts/secrets come from env/local config — never commit real credentials.
- miteve-api: `api.base-url` (Miteve API base URL), `api.timeout-seconds=30`. Used only for the suggestion list and the final upload. The frontend makes HTTP calls via `tauri-plugin-http` against that base.
- TMDB + scrape: `tmdb.api-key` lives ONLY in the Rust core config (never in the JS bundle, never in `VITE_*`, never in IPC responses). `lamovie.base-url`/`fast-api`, `lamovie.la.*`, provider bases (`jkanime/latanime/monoschinos/tioanime/animefenix/animeflv/consumet/nyaa/jikan`) and `*.enabled` flags are toggled via env (`JKANIME_ENABLED`, etc.); do not hardcode URLs in services.
- FFmpeg: `ffmpeg.work-dir` (defaults to lamovie's `download_dir`), `ffmpeg.timeout-minutes=120`, profiles 1080p/360p/DASH. The work dir comes from `LAMOVIE_DOWNLOAD_DIR`/config; the `ffmpeg`/`ffprobe`/`unrar` binaries are resolved from config or PATH.
- Upload: `upload.remote-path` (logical destination in miteve-api), `upload.timeout-minutes=30`. The JWT does not go in config: it is read from the OS keychain/stronghold on every request (see `auth-server`).
- JWT: captured from the `Authorization` header of the login response and stored in keychain/stronghold (`tauri-plugin-stronghold` or the OS keyring). Storing it in `localStorage`, plain project files, logs, or serialized frontend state is forbidden. If persistence is lost, re-login; there is no committed static key.
- Never commit real `.env`, local config overrides, or tokens/API keys pasted into issues/PRs/logs. Redact in logs (`Authorization: Bearer ***`, `api_key=***`).

## Ordering

- Config file order is contract: `api` → `tmdb`/`lamovie` → anime fallbacks → `ffmpeg`/`archive`/`upload` → `timeouts`. New keys go in their section.

## Naming

- Env `UPPER_SNAKE`; config keys `lowercase.dot`: `api.base-url`, `upload.remote-path`, `ffmpeg.timeout-minutes`, `anime_fallback.providers`. `${VAR:default}` placeholders with safe non-secret defaults only.

## Verification

- `cargo check`/`cargo test` resolves all config without panicking; `git status` shows no secret files staged; the config `git diff` contains only `${VAR}`/key references, no literal secrets.
- `rg "VITE_|localStorage" src/` contains no `TMDB` or `token`/`jwt`; the TMDB API key does not appear in `dist/` after `npm run build`.

## Out of scope

- Do NOT write queries here. See `pagination-filtering`.
- Do NOT run migrations here. See `batch-jobs-scheduling`.
- Do NOT change auth logic here. See `auth-server`.
