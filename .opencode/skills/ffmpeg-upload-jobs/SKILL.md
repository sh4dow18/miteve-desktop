---
name: ffmpeg-upload-jobs
description: Use when working on local transcode, verify, or upload jobs in miteve-desktop under src-tauri/src/services/ffmpeg.rs, verify.rs, upload.rs and src-tauri/src/commands/ with jobId polling.
license: MIT
compatibility: opencode
---

# FFmpeg Upload Jobs — transcode + verify + upload only

This skill covers ONLY the local "obtain content" pipeline: `src-tauri/src/services/ffmpeg.rs`, `src-tauri/src/services/jobs.rs`, `src-tauri/src/services/verify.rs`, `src-tauri/src/services/upload.rs`, and their commands in `src-tauri/src/commands/{ffmpeg,upload}.rs`. It does NOT cover scrapers (TMDB/lamovie/anime), auth, or upload UI. The Miteve API is only touched for the final upload.

## Actionable checklist

- [ ] Creation: commands `start_transcode` (profiles `1080p`/`360p`) and `start_transcode_dash` validate input (serde + explicit validation: source file exists, profile allowed) → enqueue a job in `services/jobs.rs` → return `{ jobId }` (202 equivalent). No inline transcoding in the command; no pricing math.
- [ ] Polling: command `get_job(jobId)` returns `{ jobId, status: 'queued'|'running'|'done'|'error', progress?: number, outputPath?: string, error?: string }`; the service also emits a `job://progress` event. Client (`useObtainContent`) listens to the event or polls with backoff (2s→5s→15s, cap ~5min) and stops on `done/error`.
- [ ] Verify: command `verify_output` (single file: size/hash/ffprobe) and `verify_dash` (DASH manifest: validates MPD + accessible, complete segments) → `{ ok: boolean, details? }` before marking ready to upload. Hash/signature verified BEFORE accepting the file.
- [ ] Upload: command `upload_processed` uploads ONLY already-processed, verified files to miteve-api using the JWT from keychain/stronghold (see `api-client-auth`). No reprocessing during upload; if `verify_*` fails, nothing is uploaded.
- [ ] Friendly ES errors: `done` with sanitized local `outputPath` (never internal temp paths or credentials); `error` with a generic message (`"La conversión falló, intenta de nuevo"`) + internal `logError` with `jobId`. Never send stack traces or internal paths to the frontend (see `error-handling`).
- [ ] Cleanup: temporary jobs expire (TTL or purge task in `services/jobs.rs`); temp artifacts in the app temp dir are deleted if >24h without reference; idempotency by `idempotency-key` or `fileId+perfil` → same `jobId` if already `queued/running`. No leftover `.part`, extracted `.rar`, or orphan DASH segments.
- [ ] Flow example: `SourceModal.tsx` → invoke `start_transcode` 1080p → `{jobId}` → poll `get_job`/`job://progress` event → `done` → invoke `verify_dash` → invoke `upload_processed` → `sonner` ES toast.

## Order per file

- Command (`src-tauri/src/commands/ffmpeg.rs`): `#[tauri::command] async fn start_transcode(state, req) -> Result<JobHandle, AppError>` → validate input → ONE service fn (`jobs::enqueue`, `jobs::get`, `verify::dash`) → `Result<_, AppError>`. No business logic, no direct ffmpeg/unrar invocation, no HTTP.
- Service (`src-tauri/src/services/ffmpeg.rs`): build `ffmpeg` args (1080p/360p/DASH), spawn + progress parsing, cancellation; `jobs.rs`: state machine + TTL + idempotency; `verify.rs`: validations; `upload.rs`: final HTTP client.

## Naming

- Commands snake_case (`start_transcode`, `get_job`, `verify_dash`, `upload_processed`). Job IDs UUID/string. Log `actionName`: `"FFmpeg.1080p.start"`, `"FFmpeg.job.get"`, `"Upload.verifyDash"`. Exact lowercase states `queued/running/done/error`.

## Verification

- `cargo test` in `services/{jobs,ffmpeg,verify}`; invoke `start_transcode` with `{}` → `AppError::Validation` with ES message; real job with a 5s fixture → `done` with `outputPath`; `get_job` transitions `queued→running→done`.
- `verify_dash` with a broken MPD → `{ ok: false }` without panic; `upload_processed` with failed verification → controlled error, no request to miteve-api.
- `grep SECRET`/`TMDB_API_KEY` in this pipeline's commands/services exposes no keys; `npm run build` and `cargo test` green.

## Out of scope

- Do NOT implement scrapers or TMDB here. See `tmdb-client`.
- Do NOT define auth/JWT here. See `auth-client`, `api-client-auth`.
- Do NOT define the local storage schema here (only write the result). See `docs/architecture.md`.
- Do NOT define secrets here. See `api-client-auth`.
- Do NOT define upload UI here. See `tailwind-theming`, `search-filter-pattern`.
