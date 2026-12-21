---
name: api-docs-openapi
description: Use when documenting the miteve-api endpoints consumed by miteve-desktop (suggestions list, login, final upload) and the Tauri IPC command contracts in docs/.
license: MIT
compatibility: opencode
---

# API Docs OpenAPI — Single Responsibility: contract documentation only

This skill covers ONLY contract documentation in `docs/`: the miteve-api endpoints the desktop consumes (suggestion list, login, final upload) and the Tauri command contract (`src-tauri/src/commands/*` ↔ `src/shared/api/*`). It does NOT cover command logic, auth internals, or tests.

## Rules

- HTTP contract source: miteve-api's OpenAPI (`/v3/api-docs` + Swagger UI on the server, Springdoc), current prefix `new-api`. The desktop does not host Swagger: document in `docs/miteve-api-contract.md` only the endpoints it uses: `POST new-api/login`, `GET new-api/suggestions` (or equivalent suggestion-list route), `POST new-api/upload` (final upload). If an endpoint is not in the contract, it is not consumed.
- Each contract entry includes: method + path, auth (`Bearer JWT` in `Authorization`), `page/size/sort/search` params, `200/201`, `400`, `401`, `404`, `409/422`, `503` codes, and a mandatory real example: `GET new-api/suggestions?page=0&size=20`, `POST new-api/upload` (multipart + `checksumSha256`), `POST new-api/login` with the `Authorization` header in the response. No example = incomplete doc.
- Tauri contract in `docs/ipc-contracts.md`: each command (`commands/suggestions.rs`, `commands/upload.rs`, `commands/pipeline.rs`, `commands/jobs.rs`, `commands/auth.rs`) documents the `invoke` name, input payload, typed response (`src/shared/api/types.ts`), and error shape `{ code, message }`. Keep Rust (`serde`) and TS types in sync.
- Versioning: the `new-api` prefix is the current API version; breaking change → new prefix in miteve-api, never break `new-api/*` without deprecation (`@Deprecated + @Operation(deprecated=true)` on the server) and update `docs/miteve-api-contract.md`. The Tauri command contract is versioned with the app (`package.json`/`Cargo.toml` in sync with `tauri.conf.json`).
- Doc security: never include tokens, passwords, TMDB API keys, or real internal hosts in examples; use `Authorization: Bearer <jwt>` and placeholders. Public Swagger on the server = security failure on the API side; the desktop must not assume it is available in prod.

## Ordering

- `docs/miteve-api-contract.md` (login → suggestions → upload) → `docs/ipc-contracts.md` per feature (suggestions, pipeline, jobs, upload, auth) → synced `src/shared/api/types.ts` types → verifiable examples.

## Naming

- Sections/tags lowercase plural (`sugerencias`, `auth`, `upload`, `jobs`). Command names/`operationId` in `camelCase` (`getSuggestions`, `uploadFile`, `enqueuePipeline`). Versions `new-api`, `new-api-v2` (never `v1_final2`).

## Verification

- `docs/miteve-api-contract.md` contains the 3 consumed endpoints with examples and every code handled by `src/shared/api/*`; `rg "GET new-api/suggestions" docs/` non-empty.
- Every command registered in `src-tauri/src/lib.rs` (`tauri::generate_handler!`) appears in `docs/ipc-contracts.md` and has a type in `src/shared/api/types.ts`; `rg "invoke<" src/` shows no undocumented commands.
- `npm run build` green after type changes; `docs/` has no secrets (`rg "Bearer [A-Za-z0-9._-]{20,}|sk-|api_key=" docs/` empty).

## Out of scope

- Do NOT implement endpoint logic here. See `scrape-upload-ffmpeg`.
- Do NOT change auth/JWT internals here. See `auth-server`.
- Do NOT change error formats here. See `scrape-upload-ffmpeg`.
- Do NOT add tests here beyond a contract smoke. See `pagination-filtering`.
- Do NOT touch real pagination here. See `pagination-filtering`.
