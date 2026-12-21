---
name: tauri-ipc
description: Use when wiring React to Rust in miteve-desktop: Tauri commands, events, channels, job state and typed errors over invoke().
license: MIT
compatibility: opencode
---

# Tauri IPC - invoke, events and jobs

Covers ONLY the React ↔ Rust bridge (`src-tauri/src/commands`, `src/shared/ipc`). Does not cover the media pipeline (see `local-media-pipeline`) or HTTP to the API (see `api-client-auth`).

## Order

1. **Command = short operation; job = long operation.** A `#[tauri::command]` that starts heavy work immediately returns a `JobId` and the work runs in `tauri::async_runtime::spawn`. Never block the command with a download or a minutes-long ffmpeg run.
2. **Job state in Rust**: `tauri::State<JobRegistry>` with `Mutex<HashMap<JobId, JobState>>`; `JobState { status: Running | Completed | Failed, progress: f32, log_path: PathBuf }`. Persist it if the job must survive app restarts.
3. **Progress through events, not polling**: `app.emit("pipeline://progress", ProgressEvent { job_id, step, percent, message })`, `pipeline://log` for ffmpeg lines and `pipeline://done` with `Result<JobOutput, PipelineError>`. The frontend listens with `listen()` and drops the `UnlistenFn` in the `useEffect` cleanup.
4. **Long streams** (ffmpeg stdout): `tauri::ipc::Channel<LogLine>` as a command argument - delivers incrementally without flooding the event bus.
5. **Typed errors**: `PipelineError` enum with `thiserror` + `impl Serialize`; the command returns `Result<T, PipelineError>` and TS defines the same discriminated union (`{ kind: "ffmpeg", message }`...). Never a generic `String` as the error.
6. **HTTP to the Miteve API from the frontend**: `@tauri-apps/plugin-http` (Tauri's `fetch`), not `window.fetch` - the request leaves from the Rust process and avoids CORS.

## Naming

- Rust commands in `snake_case` (`start_pipeline`, `get_job`, `cancel_job`, `tmdb_search`); in TS `invoke("start_pipeline", { reportId, options })` - `camelCase` args in TS ↔ `snake_case` in Rust (Tauri converts them).
- Events: `domain://event` (`pipeline://progress`, `pipeline://log`, `pipeline://done`).
- TS mirrors: `src/shared/ipc/commands.ts` and `src/shared/ipc/events.ts`.

## miteve-desktop examples

- OK: `const jobId = await invoke<string>("start_pipeline", { reportId: 12 })` → `listen<PipelineProgress>("pipeline://progress", ...)` → `invoke("cancel_job", { jobId })` from the cancel button.
- WRONG: `await invoke("download_and_transcode_all", ...)` waiting 40 minutes with a frozen UI.
- WRONG: `setInterval` polling `get_job` every 60 s (the old miteve-web pattern; events remove it).

## Verification

- `cargo check` in `src-tauri` clean; `tsc --noEmit` clean.
- A cancelled job emits `pipeline://done` with a `Cancelled` error and leaves no orphan ffmpeg processes.
- Closing the window during a job terminates child processes (kill on `RunEvent::Exit` or when the last handle is dropped).

## Out of scope

- Download/unrar/ffmpeg/DASH rules: see `local-media-pipeline`.
- Login, JWT and API calls: see `api-client-auth`.
- UI and styling: see `tailwind-theming`.
