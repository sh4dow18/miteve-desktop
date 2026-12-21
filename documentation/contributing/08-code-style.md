# Code Style

> Tauri 2 (Rust core) + React 19 + TypeScript strict + Vite + Tailwind v4.
> See skills `srp-audit`, `tauri-ipc`, `error-handling`, `tailwind-theming`, `a11y`, `local-media-pipeline`.

- Visible UI text in Spanish; code, comments, commits, issues, PRs and docs in English.
- TypeScript strict, no `any`; variables/functions camelCase, types PascalCase, `List` suffix for lists, barrels `index.ts`.
- Rust: commands return `Result<T, AppError>` (serializable `{ code, message }`); no `unwrap()`/`expect()` in service logic; map errors to clear messages without stacks, paths, keys or tokens.

## Frontend (`src/`)

```text
features/<feature>/{ui,model}/   # suggest-content, obtain-content, login
shared/{api,ipc,lib,styles,ui}/  # Tauri command client, errors, tokens, primitives
```

- Layer rule: `features -> shared` (`shared` never imports `features`); React only talks to Rust through `invoke` (`src/shared/ipc/commands.ts`, `events.ts`); HTTP uses the Rust-side fetch wrapper, never `window.fetch` or `axios` in components.
- Long jobs return a `JobId` and stream events (`pipeline://progress`, `pipeline://log`, `pipeline://done`); no polling loops, clean up `listen()` in `useEffect`.
- Styling only with Tailwind v4 tokens (`src/shared/styles/globals.css`, fixed dark background `#141414`), no hardcoded colors in features, reuse `src/shared/ui/*`; `style="..."` forbidden except CSS tokens.
- Every risky call is wrapped with `handleAsync`/`logError` (`src/shared/lib/errors.ts`); ES messages centralized in `src/shared/lib/messages.ts`, shown with `sonner` toasts.
- Scope: only the "Solicitar contenido" tab; no local database, streaming or player.

## Rust (`src-tauri/src/`)

```text
main.rs        # only starts run()
lib.rs         # plugins + invoke_handler registration
commands/      # #[tauri::command] thin handlers: validate, delegate to ONE service, map errors
services/      # miteve-api client, config, scrape, download, unrar, ffmpeg, DASH verify, upload
```

- `commands -> services`; services never depend on Tauri `State`/`Window`. One domain per file.
- Heavy work runs in `tauri::async_runtime::spawn`; commands return immediately.
- Pipeline steps are idempotent/resumable, follow the naming contract and check disk space (`local-media-pipeline`).
- Capabilities live in `src-tauri/capabilities/default.json`; keep permissions minimal.
- Config/secrets only in the Rust core (`src-tauri/src/services/config.rs`, keychain/stronghold); never in TS or IPC responses.

## Verification

- `npm run build` (TypeScript + Vite) and `cargo check --manifest-path src-tauri/Cargo.toml`
- `cargo fmt --manifest-path src-tauri/Cargo.toml` / `cargo clippy --manifest-path src-tauri/Cargo.toml`
- `cargo test --manifest-path src-tauri/Cargo.toml` and `npx vitest run` when frontend tests exist (see `desktop-testing`)
