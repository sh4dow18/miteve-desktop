---
name: scrape-upload-ffmpeg
description: Use when working on the miteve-desktop local pipeline ("obtener contenido") in the Tauri Rust core: scrape fallback chain, ffmpeg jobs, and final upload to miteve-api as idempotent background jobs.
license: MIT
compatibility: opencode
---

# Scrape Upload Ffmpeg — bulk ingest and media pipeline only

This skill covers ONLY the local "obtener contenido" pipeline in the Rust core: `src-tauri/src/services/scrape/*` (orchestrator, Lamovie, anime fallback with providers), `src-tauri/src/services/ffmpeg/*` (1080p/360p/DASH transcode and packaging), `src-tauri/src/services/upload/*` (final upload of already-processed files to miteve-api), `src-tauri/src/services/archive/*`, and `src-tauri/src/commands/pipeline.rs|jobs.rs`. The Miteve API is used only for the suggestion list (`src/features/sugerencias/*`) and the final upload. It does NOT cover UI design or generic repositories.

## Rules

- The scrape chain order is contract and lives in the Rust core config (never hardcoded): `lamovie.org` → `lamovie.la` → `jkanime → latanime → monoschinos → tioanime → animefenix → animeflv → consumet → nyaa`, metadata via `jikan.api`, gated by `anime_fallback.enabled` + `*.enabled` flags + the `anime_fallback.providers` list. Never reorder or hardcode URLs in services; read flags and providers from config. Services: `src-tauri/src/services/scrape/` (`job.rs`, `lamovie.rs`, `fallback.rs`).
- Idempotent jobs: scrape/ffmpeg/upload must be safe to retry (natural key `tmdb_id`/slug `content.id`, `season_id=contentId-seasonNumber`, `episode_id=seasonId-episodeNumber`). Duplicate trigger → same result, no duplicate rows or files. `verify-dash`-equivalent check: re-run the job and confirm counts unchanged.
- FFmpeg: `ffmpeg.work-dir` (`download_dir` in config), `ffmpeg.timeout-minutes=120`, profiles 1080p/360p/DASH. Long jobs run async off-request (`tauri::async_runtime::spawn` / `spawn_blocking`); Tauri commands (`commands/pipeline.rs`) only enqueue and return a `job_id`, never block the UI. Never run ffmpeg inline in a CRUD command.
- Final upload: `services/upload/` reads `upload.*` (miteve-api base URL, logical `remote-path`, timeout `30` min) and takes the JWT from the keychain/stronghold (see `conn-secrets`). Uploads the already-processed file over HTTP multipart; never log the token; retry with backoff; verify server-side size/checksum before marking `DONE`.
- Archive (`services/archive/`): cold-storage local move, not a delete — keep the row/record, relocate the file, store the new path.
- Errors: `PipelineError` enum (`ProviderDown`, `InvalidInput`, `NotFound`, `ServiceUnavailable`) serialized in the Tauri command response (`{ code, message }`); provider down/paused → `ProviderDown`/`ServiceUnavailable` (retryable), validation → `InvalidInput`, missing → `NotFound`. Dates via `chrono`, never untyped date strings.
- Thin Tauri commands (`commands/pipeline.rs`, `commands/jobs.rs`): enqueue/query `invoke` handlers that delegate to the job services. Orchestration across scrape→ffmpeg→upload lives in the job services, not in commands or the frontend (`src/features/pipeline/*` only reflects events/progress).

## Ordering

- Pipeline: scrape (metadata/files) → ffmpeg (transcode/package in work-dir) → upload (HTTP to miteve-api) → archive (local relocation) → content/episode records visible in the UI. Batch inserts via `services/jobs/*` (`BatchEpisodesRequest`/`BatchEpisodesResponse`).

## Naming

- Service modules `scrape::Job`, `scrape::Lamovie`, `scrape::Fallback`, `ffmpeg::Service`, `ffmpeg::Job`, `upload::Service`; commands `enqueue_pipeline`, `get_pipeline_state`, `archive_output`. Jobs/events `camelCase` in the IPC payload (`scrapeContent`, `transcodeEpisode`, `uploadFile`).

## Verification

- `cargo check` (or `npm run tauri build`) passes; re-running a job is idempotent (second run = no new rows/files); ffmpeg job respects the 120 min timeout; upload with bad host → `ServiceUnavailable`/retry, never a token in logs; `git diff` shows no hardcoded provider URLs outside core config.

## Out of scope

- Do NOT write generic queries here. See `pagination-filtering` and `batch-jobs-scheduling`.
- Do NOT put business validation in Tauri commands. See `file-upload-archive`.
- Do NOT map miteve-api HTTP error codes here. See `api-docs-openapi`.
- Do NOT commit hosts, tokens, or API keys. See `conn-secrets`.
