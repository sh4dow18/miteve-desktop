---
name: tmdb-client
description: Use when touching TMDB access in miteve-desktop via src-tauri/src/services/tmdb.rs with Rust-side cache, dedupe, rate-limit, retry, and image fallback.
license: MIT
compatibility: opencode
---

# TMDB Client — src-tauri/src/services/tmdb.rs only

This skill covers ONLY the centralized TMDB client in the Rust core. It does NOT cover UI, business commands, secrets outside `services/config.rs`, or pipeline domain mappers (those live in `services/scrapers`). The TMDB API key lives only in the Rust core config; the frontend never sees it.

## Actionable checklist

- [ ] Single access point: every TMDB fetch goes through `src-tauri/src/services/tmdb.rs` (`search_multi`, `get_movie_detail`, `get_tv_detail`, `get_season`, image helpers). `api.themoviedb.org` is forbidden in `src/` and in any other module of `src-tauri/src`. Verify with `grep -r "themoviedb" src src-tauri/src | grep -v "services/tmdb"`.
- [ ] Key in Rust core only: read `TMDB_API_KEY` from `src-tauri/src/services/config.rs` (core config or environment variable read at startup). Never `VITE_*` or `import.meta.env`; never in `src/`. The frontend consumes domain types via commands (`search_tmdb`, `resolve_source`). `grep TMDB_API_KEY src` is empty.
- [ ] Cache + dedupe: in-memory cache (1h TTL, e.g. `moka` or `Mutex<HashMap>`) inside the TMDB fetch; dedupe concurrent requests to the same URL (single-flight: `OnceCell` or in-flight map). Pipeline loaders reuse the same cache, no triple fetch of the same title.
- [ ] Rate-limit + retry: simple throttle (≈ 40 req/10s TMDB) + exponential retry on 429/5xx (max 3, `Retry-After` respected). Final error → `AppError::Tmdb`; the frontend shows a friendly ES fallback (`"No pudimos cargar este catálogo, intenta de nuevo"`), logs via `error-handling`, never sends stacks to the client.
- [ ] Images: helper `tmdb_image(path, size)` with `https://image.tmdb.org/t/p/{w342|w500|w780|original}` returning `Option<String>` (None when path is null). The frontend renders `<img loading="lazy">` with the already-built URL; fallback: null poster → local placeholder `/placeholder-poster.png` + real `alt`. Example: `SuggestionRow.tsx` never builds TMDB URLs by hand, it uses the field resolved by the command.
- [ ] Types: TMDB responses are deserialized and mapped to domain types (`Content`, `EpisodeMetadata` in `src/shared/api/types.ts`, mirroring the Rust structs) at the Rust client boundary; the UI receives domain types, not raw TMDB JSON.

## Order per file

- `tmdb.rs`: consts (`BASE_URL`, `IMG_BASE`) → `headers()` (Bearer from `config.rs`) → `tmdb_fetch(path)` (dedupe+retry+cache) → domain functions → `tmdb_image()` helper. All `async` (`reqwest`), strict typing, no pipeline business logic.
- `config.rs`: single reader of `TMDB_API_KEY` and the miteve-api base URL; exposes getters, never logs values.

## Naming

- Functions `get_*`/`search_*` snake_case (`search_multi`, `get_season_episodes`). Image helper `tmdb_image`. Logs `actionName: "TMDB.searchMulti"`.

## Verification

- `grep -rn "api.themoviedb\|TMDB_API_KEY" src src-tauri/src | grep -v "services/tmdb\|services/config"` is empty.
- `cargo test` with HTTP mock (wiremock/mockito): 429 → 3 retries + final error; cache hit does not repeat the request; concurrent dedupe performs 1 request. Frontend via `vitest-unit-testing` renders the ES fallback on `AppError::Tmdb`. `npm run build` + `cargo test` with 0 errors.

## Out of scope

- Do NOT define lamovie/anime scrapers here (TMDB only). See `ffmpeg-upload-jobs`, `docs/pipeline.md`.
- Do NOT define secret storage here (config read only). See `api-client-auth`.
- Do NOT define business commands here. See `srp-audit`.
- Do NOT define error copy beyond the fallback. See `error-handling`.
- Do NOT expose the key to the frontend by any route (not even a debug command). See `docs/security.md`.
