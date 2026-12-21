---
name: file-upload-archive
description: Use when handling large multipart uploads from miteve-desktop to miteve-api, checksum verification, resume, quarantine, and tmp cleanup in the Tauri Rust core.
license: MIT
compatibility: opencode
---

# File Upload Archive — Single Responsibility: file ingest only

This skill covers ONLY `src-tauri/src/services/upload/*`, `src-tauri/src/services/archive/*`, `src-tauri/src/commands/upload.rs`, and `verify-dash` verification. It does NOT cover scrape scheduling, transcode params, or auth.

## Rules

- Actors: `services/upload/` (HTTP multipart client to miteve-api, JWT from keychain/stronghold), `commands/upload.rs` (`invoke` commands to upload/verify), `services/archive/` (`verify-dash` check + cold-storage move). Never build `Command::new("scp")` from concatenated strings or expose credentials in arguments; use the HTTP client with typed config.
- Large multipart: stream to disk (never load the whole file into memory — read a `tokio::fs::File` in chunks), type limit by extension/mime (`mp4|mkv|mpd|m4s`) + size cap → `InvalidInput` error in the command. The frontend (`src/features/pipeline/*`) never handles the binary: it only invokes commands and listens for progress.
- Resume: chunked upload (`chunkNumber/totalChunks/uploadId`) or `Content-Range`; retry resumes from the last persisted chunk, not from zero. `verify-dash` recomputes SHA-256 of the `.mpd` + segments and compares it against the manifest; mismatch → verification error (409/422 equivalent), never mark `DONE` blindly.
- Basic antivirus: signature/magic-byte scan + block executables (`exe|sh|bat|jar`); if `clamdscan` is available, run it with a timeout; quarantine in `<work-dir>/quarantine`. Every rejection → `InvalidInput` error + log `WARN module=upload action=rejected`.
- Tmp cleanup: `try/finally` (or RAII guard) removes staging on both success and failure; a periodic job purges `work-dir` with `mtime > 24h` (see `batch-jobs-scheduling`). Free-space check before accepting: no space → `ServiceUnavailable`.

## Ordering

- `commands/upload.rs` validates type/size → staging in `ffmpeg.work-dir/staging` → antivirus → `services/upload` HTTP multipart to miteve-api → `services/archive` `verify_dash` checksum → `DONE` + tmp cleanup.

## Naming

- Commands `upload_file`, `upload_chunk`, `verify_dash`; event `upload://progress`. Fields `uploadId`, `chunkNumber`, `totalChunks`, `checksumSha256`. Directories `staging/`, `quarantine/`.

## Verification

- `invoke("upload_file", { path: "QA_big.mp4" })` → `200/201`; chunk retry duplicates without corrupting; `verify_dash` on an altered file → verification error (409).
- `ls $WORK_DIR/staging` empty after success and after failure; `rg "Command::new\(\"scp\"\)" src-tauri/src/services/` empty.
- `cargo test` with an upload command/service test + mocked `UploadService` green; `QA_*.exe` rejected with `InvalidInput`.

## Out of scope

- Do NOT schedule or transcode here. See `batch-jobs-scheduling`.
- Do NOT define `work-dir/timeout/upload` here. See `conn-secrets`.
- Do NOT expose byte metrics outside utils. See `batch-jobs-scheduling`.
- Do NOT change base error codes. See `scrape-upload-ffmpeg`.
- Do NOT paginate file listings here. See `pagination-filtering`.
