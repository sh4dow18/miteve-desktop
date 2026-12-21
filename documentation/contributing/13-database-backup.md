# Backup

> Desktop has no local database; this is what local state exists and what is backed up server-side.

---

## Scope

- MiTeVe-Desktop has **no local database** (no SQLite, Room or PostgreSQL). Suggestions, reports and
  status live in `miteve-api`, so PostgreSQL backups (`pg_dump`/`pg_restore`) belong to the API/server,
  not this repo.
- There is no export command, no `.bak` format and no DB restore flow in the app.

---

## Local state worth keeping

| State | Where | Notes |
| ----- | ----- | ----- |
| Rust core config | per-user local config file (`src-tauri/src/services/config.rs`) | May hold `tmdb.api-key`; treat backups as secret |
| In-flight job state | Rust job registry (`JobRegistry`, persisted when a job must survive restarts) | Only needed to resume an interrupted job |
| Pipeline workdir | `{appDataDir}/work/{reportId}/` | Only needed to resume an interrupted job |
| Job logs | `{appDataDir}/logs/job-{id}.log` | Evidence for pipeline failures |
| JWT | OS keychain/stronghold (`miteve_token`) | Never back up or copy; re-login if lost |

---

## Rules

- Never commit config backups, workdir contents, logs or keychain/stronghold exports; `logs`, `*.log`,
  `node_modules`, `dist` and `src-tauri/target` stay untracked.
- Clean intermediates only after the upload is verified (`local-media-pipeline`).
- Server-side DB backup and restore: follow the `miteve-api` docs and the DB owner.

See [Connections](12-connection-strings.md), [FAQ](21-faq.md), `local-media-pipeline` and `conn-secrets`.
