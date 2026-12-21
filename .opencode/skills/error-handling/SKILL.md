---
name: error-handling
description: Use when handling errors in miteve-desktop via shared lib helpers, Rust AppError, and sonner toasts with friendly Spanish messages.
license: MIT
compatibility: opencode
---

# Error Handling — error handling only

This skill covers ONLY error handling via `src/shared/lib/errors.ts` + `sonner` and the sanitized `AppError` from the Rust core. It does NOT cover formatting or business logic.

## Order

1. Create/use `src/shared/lib/errors.ts` with `handleAsync<T>(fn, actionName)` for async results and `logError(level, actionName, error)` for manual logging. If it does not exist yet, create it with that signature before scattering try/catch blocks.
2. Every risky call (`invoke` for the ffmpeg/verify/upload pipeline, suggestions fetch, login, keychain) is wrapped in `handleAsync` with an explicit `actionName`: `"SuggestContent.load"`, `"ObtainContent.start"`, `"Upload.verifyDash"`.
3. Rust: commands return `Result<T, AppError>` (`src-tauri/src/services/errors.rs`) with a sanitized `{ code, message }`; the full stack goes only to the local core log, never in the response. No `unwrap()`/`expect()` on runtime paths.
4. Display: `toast.error(...)` with friendly ES via centralized strings (`src/shared/lib/messages.ts`), never a traceback, panic, or raw 500. Technical logging only in `logError` / core log; never expose `TMDB_API_KEY`, JWT, or internal paths in the user-facing message.

## Naming

- `actionName` format `"Component.action"` or `"Command.method"` (`"FFmpeg.start"`). `logError` levels: `error|warn|info`. ES messages: `"No pudimos cargar el contenido. Intenta de nuevo."`.

## miteve-desktop examples

- ✅ `useObtainContent.ts`: ffmpeg/verify failure → `logError("error", "ObtainContent.transcode", err)` + `toast.error("La conversión falló, intenta de nuevo")` + retryable state.
- ✅ `useSuggestContent.ts`: suggestions list failure → ES toast + retry button, without leaking the backend error.
- ✅ `services/upload.rs`: miteve-api HTTP error → generic `AppError::Upload { code, message }`; raw status/body only to the log.
- ❌ `try { ... } catch (e) { console.log(e) }` scattered across `ObtainContentPanel.tsx`, `SuggestionTable.tsx`, `useLogin.ts`.
- ❌ `Err(e.to_string())` exposing a stack or absolute path to the frontend.

## Verification

- `grep -rn "console\.\(log\|error\)" src` only allows logs via `logError`. `npm run build` and `cargo test` clean.
- A command with invalid input returns `AppError` with `code` and ES message, no panic.

## Out of scope

- Do NOT define formatting here. See `docs/architecture.md`.
- Do NOT define user copy outside `messages.ts` here. See `docs/architecture.md`.
- Do NOT define API scope here. See `api-client-auth`.
- Do NOT define visual toasts here. See `tailwind-theming`.
