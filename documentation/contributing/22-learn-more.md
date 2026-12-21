# Learn More

> End of general information. Advanced technical documentation for MiTeVe-Desktop.

If you made it this far, you have already reviewed [CONTRIBUTING.md](../../CONTRIBUTING.md) and the
[contributing](.) guides. Now continue with the technical documentation by area.

---

## Technical documentation by goal

| Area | Topics |
| ---- | ------ |
| Request content | `tauri-ipc` (invoke/events), `search-filter-pattern`, `pagination-filtering`, `motion-ux`, `a11y`, `tailwind-theming` |
| Suggestions | `api-client-auth` (`tauri-plugin-http`, JWT), `pagination-filtering`, `error-handling` |
| Local pipeline | `local-media-pipeline` (scrape, download, unrar, ffmpeg 1080p/360p, DASH, verify, upload), `scrape-upload-ffmpeg`, `ffmpeg-upload-jobs`, `file-upload-archive`, `tmdb-client`, `batch-jobs-scheduling` |
| Auth | `auth-client`, `auth-server`, `api-client-auth` (JWT in keychain/stronghold, `read-admin-page` guard) |
| Config / Secrets | `conn-secrets` (Rust core config, `api.base-url`, `tmdb.api-key`, env overrides) |
| Quality | `desktop-testing`, `vitest-unit-testing`, `srp-audit`, `error-handling` |
| Release | `release` + `version-tag` (GitHub Releases, fixed asset names, unsigned installers), `git-flow`, `pr-description` |
| Issues / Workflow | `issue-bug`, `issue-feature`, `issue-task`, `issue-flow` |

Full skill descriptions live in `.opencode/skills/` and in [AI Usage](20-ai.md).

---

## Folder structure (target)

```text
src/
├── features/        # UI features (content requests, suggestions, pipeline status, login)
└── shared/          # components, Tauri command client, config, utilities
src-tauri/src/
├── commands/        # #[tauri::command] handlers exposed to the window
├── services/        # miteve-api client (suggestions + upload) and local retrieval pipeline
├── lib.rs           # plugins + invoke_handler registration
└── main.rs          # only starts run()
```

See `AGENTS.md` for the layer rule (`React -> invoke -> commands -> services`).

---

## Adding new documentation

1. Create the file in `documentation/contributing/...` according to the area.
2. Update the table in this file.
3. Update the link in `CONTRIBUTING.md` if applicable.
