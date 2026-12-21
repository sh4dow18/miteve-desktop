---
name: auth-client
description: Use when working on login, JWT session, admin guards, or logout in miteve-desktop with the JWT from the login Authorization header stored in keychain/stronghold.
license: MIT
compatibility: opencode
---

# Auth Client — session + guards only

This skill covers ONLY client auth (`src/shared/lib/auth.ts`, `src/features/login/**`, `src-tauri/src/services/auth.rs`, `src-tauri/src/commands/auth.rs`) and the guard for the single admin tab ("solicitar contenido"). It does NOT cover secrets/env config or API business.

## Order

1. **Single session in keychain/stronghold**: login (`POST` to miteve-api via `tauri-plugin-http`, see `api-client-auth`) returns the JWT in the `Authorization` response header. Command `save_token` stores it in keychain/stronghold (entry `miteve_token`); `get_token` exists only for the HTTP wrapper; `clear_token` removes it. Never `localStorage`, `sessionStorage`, plain files, or logs. One holder only (keychain/stronghold), never two.
2. **Decode in Rust**: `services/auth.rs` decodes the JWT payload (base64url + exp) and exposes `get_session() -> { authenticated, authorities, exp }` to the frontend. Authorities from `authorities ?? roles`, array or space-separated string. The frontend never receives the raw token to decode it.
3. **Guards**: missing or expired session → login screen; session without `read-admin-page` → "sin permiso" screen; the "solicitar contenido" tab is visible only with `hasAuthority(session, "read-admin-page")`. The guard applies in the UI and in the data command (the suggestions list requires authority in Rust/API); never gate admin by hiding the tab only.
4. **UI**: `src/features/login/ui/LoginPage.tsx` + `src/features/login/model/useLogin.ts`; `hasAuthority(session, "read-admin-page")` to hide the tab in the shell; logout → `clear_token()` + back to login.

## Naming

- Keys: `miteve_token` (keychain/stronghold). Authority: `read-admin-page`. `actionName`: `"Auth.login"`, `"Auth.guard"`.

## miteve-desktop examples

- ✅ Login OK → Rust captures `Authorization` → `save_token` into keychain → `get_session()` returns `{ authenticated: true, authorities: ["read-admin-page"] }` → "solicitar contenido" tab passes; logout → `clear_token()`.
- ❌ Storing the JWT in `localStorage` or a JSON file on disk (leaves it exposed).
- ❌ Calling `get_token()` from the UI to decode it or put it in React state; decoding lives in `services/auth.rs`.

## Verification

- No token → login; token without `read-admin-page` → no permission; expired token → `clear_token()` + login. `npm run build` and `cargo test` clean.
- `grep -rn "localStorage\|sessionStorage" src` does not reference the token.

## Out of scope

- Do NOT define env/secrets here. See `api-client-auth`.
- Do NOT define API bodies here. See `srp-audit`.
- Do NOT define ES copy here. See `error-handling`.
- Do NOT define manual QA here. See `docs/qa.md`.
