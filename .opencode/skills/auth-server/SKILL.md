---
name: auth-server
description: Use when changing auth in miteve-desktop (client side): miteve-api login, JWT from the Authorization header stored in keychain/stronghold, Bearer attachment via tauri-plugin-http, and 401 session handling.
license: MIT
compatibility: opencode
---

# Auth Server — access and scope only

This skill covers ONLY client-side authN/authZ: `src-tauri/src/commands/auth.rs`, `src-tauri/src/services/auth/*`, `src/shared/api/http.ts`, and token storage in keychain/stronghold. It does NOT cover UI, formatting, or business rules. The real authentication (JWT issuance/validation, BCrypt, roles/privileges) lives in miteve-api; here it is only consumed.

## Rules

- Entry: login from the app with email/password against `POST <api.base-url>/new-api/login` via `tauri-plugin-http` (Rust side, no CORS) or `commands/auth.rs`. POST only.
- Token: miteve-api returns the JWT in the login response's `Authorization: Bearer <jwt>` header (not in the body). The Rust core extracts the header, stores the token in keychain/stronghold (`services/auth/token_store.rs`), and returns only the session state to the frontend (`{ authenticated, user }`), never the raw token over IPC. Server TTL rules; do not invent lifetimes.
- Verify/use: every frontend request goes through `src/shared/api/http.ts` (`tauri-plugin-http`) and the core attaches `Authorization: Bearer <jwt>` from the store. `401` response → clear the token from keychain, emit `auth://session-expired`, and return to login; never retry in a loop. Network errors → do not clear the session.
- Passwords: the `password` field only travels in the login request, is cleared from frontend state after submission, and is never logged or persisted. Hashing/BCrypt is the server's responsibility.
- Roles/privileges: JWT claims (roles/authorities) are only for UI gating; real authorization is enforced by miteve-api on every endpoint. Do not duplicate business rules on the client.
- CORS: does not apply on desktop because requests leave the Rust core via `tauri-plugin-http`; do not open `dangerousRemoteDomainIpcAccess` or a permissive CSP to "fix" auth. Scope `tauri-plugin-http` to `api.base-url` only.
- Secrets: there is no `SECRET_KEY` or signing on the client. The JWT lives only in keychain/stronghold; never in `localStorage`, project files, logs, or serialized state. See `conn-secrets`.

## Ordering

- `src/shared/api/http.ts` (`tauri-plugin-http` wrapper + 401 handling) → `commands/auth.rs` (`login`, `logout`, `session_status`) → `services/auth/token_store.rs` (keychain/stronghold) → `auth://session-expired` event to `src/features/auth/*`.

## Naming

- Commands `login`, `logout`, `session_status`; modules `auth::token_store`, `auth::service`. Constants `UPPER_SNAKE`; `require_session()` helper to require a token before protected operations (suggestion list, upload).

## Verification

- `cargo test`/`npm run build` green; smoke: valid `POST new-api/login` → `Authorization` header present in the response, stored in keychain, `session_status` authenticated; invalid credentials → `401` propagated without storing a token.
- Expired/missing token request → `401` → token cleared + redirect to login; no retry loop.
- `rg "localStorage.*(token|jwt)|console\.log\(.*(token|Authorization|password)" src/` empty; no core log prints the token or password.

## Out of scope

- Do NOT change hosts/URLs here. See `conn-secrets`.
- Do NOT map auth errors to custom codes outside the core error contract. See `api-docs-openapi`.
- Do NOT put business rules in the HTTP wrapper. See `pagination-filtering`.
