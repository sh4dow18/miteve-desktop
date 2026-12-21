---
name: batch-jobs-scheduling
description: Use when adding background pipeline, scrape, or ffmpeg jobs in miteve-desktop (Rust core) with idempotency, retry/backoff, and persisted job state.
license: MIT
compatibility: opencode
---

# Batch Jobs Scheduling — Single Responsibility: background jobs only

This skill covers ONLY `src-tauri/src/services/jobs/*` (scheduler + queue), `src-tauri/src/services/scrape/*`, `src-tauri/src/services/ffmpeg/job.rs`, and persisted job state. It does NOT cover HTTP upload, synchronous frontend requests, or secret config.

## Rules

- Entry points: `services/jobs/scheduler.rs` (orchestrates), `services/scrape/job.rs` + `services/scrape/lamovie.rs` (primary source), `services/ffmpeg/job.rs` (1080p/360p/DASH transcode), manual batches triggered from the UI. New job → new method in the matching job module (`*Job`), never ad-hoc logic in `commands/pipeline.rs` or `commands/jobs.rs` (these only trigger/monitor).
- Mandatory anime fallback: `lamovie → jkanime → ... → nyaa` in that order, each source with its own timeout (see core config, `ffmpeg.timeout-minutes=120`). Correct:
  ```rust
  for source in &providers {
      match scrape(source).await {
          Ok(item) => return Ok(item),
          Err(e) => log::warn!("provider {source} failed: {e}"),
      }
  }
  ```
  Incorrect: one giant `try` or aborting on the first failure without a `WARN` per source.
- Scheduling with tokio in the core (`tauri::async_runtime`): interval or cron from core config (never hardcoded), with a lock (mutex/file lock) in case more than one instance could run. Long ffmpeg jobs use an interval > the 120 min timeout so they never overlap.
- Idempotency: natural key (`tmdb_id + season + episode` or `source_url` hash) checked before inserting; re-running the same batch = `0 inserts`. Persisted jobs in local SQLite (`job_execution`: `job_name`, `started_at`, `finished_at`, `status`, `attempts`, `last_error`) — in-memory state (`static RUNNING`) is forbidden.
- Retry + backoff: `max_attempts=3`, `backoff=2s→8s→32s`. Source-down error (`ProviderDown`/`ServiceUnavailable`) retries; `InvalidInput`/`AlreadyExists` does not. After exhausting: `status=FAILED` + `ERROR` log with `request_id`/`job_id`. Progress is emitted to the frontend via `app.emit("job://state", ...)`.

## Ordering

- Manual trigger (UI `src/features/pipeline/*`) or timer → `services/jobs/scheduler.rs` → `services/scrape/job.rs` (scrape + fallback) → `services/ffmpeg/job.rs` (transcode in `work-dir`, 120 min timeout) → handoff to `services/upload`/`services/archive` → persist `job_execution` → log `module=scrape|ffmpeg action=finished status=`.

## Naming

- Modules/structs `*Job` (`ScrapeJob`, `FfmpegJob`, `PipelineJob`), methods `run_daily_scrape()`, `process_pending_ffmpeg()`. Config keys `jobs.scrape.cron`, `jobs.ffmpeg.fixed_delay`. States `PENDING|RUNNING|DONE|FAILED`. Table `job_execution`.

## Verification

- `cargo test` with idempotency test (double run → 1 row) and fallback test (lamovie mock down → jkanime used) green.
- `SELECT job_name,status,attempts FROM job_execution` shows history; manual re-run does not duplicate (`AlreadyExists` or logged skip).
- Logs `scrape→ffmpeg` share the same `job_id`; the UI stays responsive and the process does not block during a long job.

## Out of scope

- Do NOT do HTTP upload here. See `file-upload-archive`.
- Do NOT define timeouts/work-dir here. See `conn-secrets`.
- Do NOT expose jobs as CRUD here beyond trigger. See `scrape-upload-ffmpeg`.
- Do NOT log job secrets/PII. See `conn-secrets`.
- Do NOT optimize job queries here. See `pagination-filtering`.
