# Logs

> Pipeline/job logs come from the Rust core as Tauri events and local files; there is no server log stack.

---

## Where logs come from

| Source | What you get |
| ------ | ------------ |
| `pipeline://progress` | `{ job_id, step, percent, message }` per pipeline step |
| `pipeline://log` | ffmpeg/processing lines for the job |
| `pipeline://done` | Final `Result<JobOutput, PipelineError>`, including cancellation |
| `{appDataDir}/logs/job-{id}.log` | Persisted log file (path exposed in job state as `log_path`) |

- Frontend listens with `listen()` and drops the `UnlistenFn` in the `useEffect` cleanup; progress comes
  from events.
- Long streams (ffmpeg stdout) use `tauri::ipc::Channel<LogLine>` instead of flooding the event bus.

---

## Rules

- Commands return typed/serializable errors (`tauri-ipc`, `error-handling`); full details go to the local
  log, while the UI shows a friendly Spanish message.
- Never log secrets: redact `Authorization: Bearer ***`, `api_key=***`, JWTs, TMDB key and tokens; the
  TMDB key never appears in responses or logs.
- No `unwrap()`/`expect()` in service logic; map errors to clear messages.
- Log start/end with `job_id` and step for traceability; see `local-media-pipeline`.

---

## Debugging

1. Reproduce in `npm run tauri dev` and note the job id.
2. Read the `pipeline://log` events and `{appDataDir}/logs/job-{id}.log`; check `get_job` for status/progress.
3. Attach sanitized evidence to the issue (objective + logs without tokens); see `bug_report.yml` and [FAQ](21-faq.md).
