---
name: pagination-filtering
description: Use when adding page/size/sort/search to miteve-desktop lists (suggestions from miteve-api, local jobs/lists) with defaults, max-size caps, and 400 on absurd values.
license: MIT
compatibility: opencode
---

# Pagination Filtering — Single Responsibility: list contract only

This skill covers ONLY the `page/size/sort/search` query params in the frontend HTTP client (`src/shared/api/*`, via `tauri-plugin-http`) and in local Tauri list commands (`src-tauri/src/commands/suggestions.rs`, local jobs). It does NOT cover contract documentation, indexes, or business logic.

## Rules

- Standard signature for every paginated list: `page=0`, `size=20`, `sort="id,asc"`, `search?` (optional). No `limit/offset/q` variants. For the suggestion list in the "solicitar contenido" tab (`src/features/sugerencias/*`), the frontend forwards `page/size/sort/search` to miteve-api through `src/shared/api/` with `tauri-plugin-http` (the request goes out from the Rust side, avoiding CORS).
- Defaults and cap: `page=0`, `size=20` (respect `10/15` where miteve-api's contract already uses them), `max-size=100`. `size>100` → cap to `100` or `400` error per the API contract; `size=-1`, `page<0`, malformed `sort` → validation error (`InvalidInput`, `400` equivalent) without calling the API. Correct: `if size == 0 || size > MAX_SIZE { return Err(ApiError::validation("size must be 1..100")); }`. Incorrect: requesting `size=1000000` or paginating/filtering in memory with `.slice()` over the full list.
- `sort` whitelist: `field,direction` against known fields (`title,asc`, `created_at,desc`); direction only `asc|desc`; unknown field → validation error. Never interpolate raw `sort` into URLs or local SQL — use a query builder/parameters.
- `search` delegates to the API (suggestions) or the local SQLite query; never filter in the UI after fetching all pages. Response carries `totalCount`: body `{"items":[],"page":0,"size":20,"totalCount":N}` or headers `X-Total-Count: N`; types in `src/shared/api/types.ts` preserve totals when mapping.
- Pagination always on the server/DB side (`LIMIT/OFFSET`); the UI only renders the page and navigation controls.

## Ordering

- `src/features/sugerencias/*` filter state (`page/size/sort/search`) → local validation → `src/shared/api/suggestions.ts` builds the query → `tauri-plugin-http` → miteve-api → map to `Page<T>` → render with `totalCount`.

## Naming

- Params `page/size/sort/search` exact. Functions `fetchSuggestions(params)`, `findSuggestions(page, size, sort, search)`. Header `X-Total-Count`. Body field `totalCount`.

## Verification

- `GET new-api/suggestions?page=0&size=20` (via `src/shared/api`) → `200` + `X-Total-Count`; `size=-1` → `400`/`InvalidInput`; `sort=bogus,asc` → `400`/`InvalidInput`; `search=QA_` filters server-side.
- `rg "find_all|findAll" src/ src-tauri/src/` shows no full listings filtered in memory; `cargo test` / `npm run build` with absurd-value validation test green.
- With a large `size`, the 100 cap is respected in the emitted request (inspect the URL in dev).

## Out of scope

- Do NOT document the contract here. See `api-docs-openapi`.
- Do NOT create indexes here. See `batch-jobs-scheduling`.
- Do NOT define the base error format here. See `scrape-upload-ffmpeg`.
- Do NOT change thresholds without updating types (`src/shared/api/types.ts`) and docs.
