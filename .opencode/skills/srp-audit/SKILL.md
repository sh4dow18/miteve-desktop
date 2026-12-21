---
name: srp-audit
description: Use when reviewing a file in miteve-desktop to verify Single Responsibility Principle and relocate misplaced functions to their correct feature, shared, or Rust service module.
license: MIT
compatibility: opencode
---

# SRP Audit — single-responsibility file review and relocation

This skill covers ONLY auditing one target file for SRP and moving misplaced logic to its correct owner. It does NOT cover formatting, secrets, or API exposure.

Trigger phrases: "check if this file follows SRP", "couple it", "this function belongs in another file", "violates single responsibility".

## Order

### 1. Define the expected responsibility

- Derive from name + folder + layer:
  - `src/features/<d>/...` → a single `<d>` business action only: `suggest-content` (paginated suggestions list), `obtain-content` (start/observe the local pipeline), `login` (session).
  - `src/shared/api/` → HTTP client (`miteve-client.ts`, `tauri-plugin-http` wrapper) only; `src/shared/lib/` → reusable helpers (errors, client auth); `src/shared/ui/` → reusable presentation; `src/shared/styles/` → tokens.
  - `src-tauri/src/commands/*` → Tauri boundary only: validate input, delegate to ONE service, map `AppError`. No business logic, no shell/ffmpeg/HTTP directly.
  - `src-tauri/src/services/*` → pure domain: scrapers (tmdb, lamovie, anime fallback), downloads, unrar, ffmpeg, verification, jobs, upload, auth, config. No Tauri `State`/`Window`, no UI knowledge.
- One domain per file. If a file has 2 responsibilities, it already fails SRP.

### 2. Inventory every function

- List handlers/helpers with signature + 1 line. For each: domain touched, data source, whether the caller needs the owning UI. Do not trust the name: read the body.

### 3. Classify

- `native`: operates on the owning UI/page or orchestrates data where the owning UI is required.
- `misplaced`: operates on a foreign domain without needing the owning UI. E.g. building ffmpeg args inside `src-tauri/src/commands/ffmpeg.rs` → `src-tauri/src/services/ffmpeg.rs`; lamovie parsing inside `useObtainContent.ts` → Rust service.
- `mixed`: does both → split: UI stays, data moves to `src/shared/` or `src-tauri/src/services/` and is imported. 
- Typical miteve-desktop signals: raw `fetch`/`plugin-http` inside `ui/*.tsx`; ES copy + colors inside `services/`; JWT decoding outside `services/auth.rs`; scraping or `Command::new("ffmpeg")` inside a command; pipeline retry logic duplicated in UI and Rust.

### 4. Decide the target (move, do not copy)

- Default: domain owner (`src/features/<d>/model/`, `src/shared/lib/`, `src/shared/api/`, `src-tauri/src/services/`). Frontend rule: `features -> shared` (`shared` never imports `features`); Rust rule: `commands -> services` (`services` never imports `commands` or Tauri types except config).
- Cut from the source, paste into the target, update imports/barrels (`index.ts`, `mod.rs`), props where applicable. Never duplicate a fetch or pipeline logic. Errors via `error-handling`.

### 5. Naming

- New helper: verb + domain (`getSuggestionsPage`, `pickSourceFallback`, `saveUploadResult`). `use*` hook in `model/`. Rust service `<domain>.rs` in `services/`.

## Verification

- Re-inventory: source is `native` only. `grep` old name: 0 broken references. `npm run build` and `cargo test` with 0 errors.

## Out of scope

- Do NOT define formatting here. See `docs/architecture.md`.
- Do NOT define theming here. See `tailwind-theming`.
- Do NOT define API scope here. See `api-client-auth`.
