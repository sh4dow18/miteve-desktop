---
name: local-media-pipeline
description: Use when implementing the desktop-side "obtain content" pipeline in miteve-desktop: scrape, download, unrar, ffmpeg transcode, DASH packaging, verify and upload of processed files.
license: MIT
compatibility: opencode
---

# Local media pipeline - from request to uploaded DASH

Covers ONLY the heavy pipeline running on the desktop (Rust). Historical source: miteve-api (`LamovieScrapeService.kt`, `AnimeFallbackService.kt`, `FfmpegService.kt`, `UploadService.kt`). Does not cover IPC (see `tauri-ipc`) or auth (see `api-client-auth`).

## Step order (idempotent, resumable)

1. **Scrape**: TMDB metadata (key only in Rust) → lamovie WP REST → Mediafire resolution → anime fallback when no Latino source exists. Save `source.json` in the workdir before downloading.
2. **Download**: stream to disk with `reqwest`; validate it is not HTML and not a tiny file before accepting it (same criterion as the API: reject if it starts with `<html` or the size is absurd).
3. **Unrar**: `unrar x -pcc -o+ <file>` via sidecar (`tauri-plugin-shell`), never in the webview. Single extracted file → rename to `{base}.mp4`.
4. **Transcode 1080p**: `ffmpeg -i {base}.mkv -map 0:v:0 -map 0:a:{a}? -map 0:s:{s}? -vf scale=1920:1080 -c:v libsvtav1 -crf 33 -preset 6 -pix_fmt yuv420p -c:a libopus -b:a 112k -ac 2 {base}-av1.mkv`.
5. **Transcode 360p** (requires the av1 file): `scale=640:360`, `libsvtav1 -crf 34 -maxrate 400k`, `yuv420p10le` → `{base}-low.mkv`.
6. **DASH**: extract `subs.vtt`; `ffmpeg -f dash -seg_duration 6 -use_template 1 -use_timeline 1 -hls_playlist 1` with av1+low → `{base}/manifest.mpd`; patch the MPD with the subtitles AdaptationSet.
7. **Verify local**: final layout identical to the remote one (`{slug}/manifest.mpd` or `{slug}/season-{N}/episode-{E}/manifest.mpd`), MPD parses and duration > 0.
8. **Upload**: send the processed DASH folder to the server (new API endpoint or SFTP) and verify with `verify-dash`. Only then mark the report as `Subido`.

## Rules

- **Idempotency**: before each step check existence (`dash/exists`, `mkv/exists`, `mp4/exists`, rar) and skip what is done. A resumed job must not re-download or re-transcode.
- **Naming contract**: do not invent names - `{slug}`, `season-{N}`, `episode-{E}`, `{base}-av1.mkv`, `{base}-low.mkv`, `subs.vtt`. Remote verification depends on it.
- **Workdir**: `{appDataDir}/work/{reportId}/`; logs in `{appDataDir}/logs/job-{id}.log`; clean intermediates only after the upload is verified (configurable policy).
- **Sidecars**: `ffmpeg` and `unrar` as `externalBin` in `tauri.conf.json`; resolve from PATH in dev, from the bundle in release. Never assume they exist on the user's system.
- **Disk space**: check free space before downloading (original + av1 + low ≈ 3x the original size).
- **Audio/subtitles**: configurable defaults (Latino audio track, Spanish subtitles).

## Naming

- Commands: `start_pipeline`, `cancel_job`, `get_job`, `verify_local`, `upload_dash`.
- `PipelineStep` enum: `Scrape | Download | Decompress | Transcode1080 | Transcode360 | PackageDash | Verify | Upload | Register`.

## Verification

- Fixture: short test video → full pipeline into a local directory, without uploading: `manifest.mpd` exists, `subs.vtt` if applicable, and `ffprobe` reports the expected duration.
- Resume test: kill the process mid-transcode → relaunch → skips completed steps.
- `unrar` with a wrong password → typed error, not a panic.

## Out of scope

- Commands/events and job state: see `tauri-ipc`.
- Suggestion/registration endpoints and auth: see `api-client-auth`.
- Report status business rules (`Solicitado | Aprobado | Rechazado | Subido`): see `file-upload-archive`.
