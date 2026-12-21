---
name: search-filter-pattern
description: Use when building search or status filtering in the "solicitar contenido" tab of miteve-desktop under src/features/suggest-content with 300ms debounce, shareable URLSearchParams, skeletons, and empty states.
license: MIT
compatibility: opencode
---

# Search Filter Pattern — suggestions list only

This skill covers ONLY `src/features/suggest-content/**` (debounce, URL params, skeletons, empty states, suggestions pagination). It does NOT cover the HTTP client (`api-client-auth`), the "obtain content" pipeline (`ffmpeg-upload-jobs`), or analytics.

## Actionable checklist

- [ ] Structure: `src/features/suggest-content/ui/SuggestContentPage.tsx` stays thin and assembles `SuggestionFilters.tsx` + `SuggestionTable.tsx` + `SuggestionEmptyState.tsx`, logic in `src/features/suggest-content/model/useSuggestContent.ts` and `model/filters.ts`. No giant inline `if (loading)` blocks; state is derived from the hook.
- [ ] 300ms debounce: input → `useDebounce(query, 300)` in `useSuggestContent`; cancel/ignore the previous request (`AbortController` or `requestId` guard) when query or page changes. Do not call `fetchSuggestions` per keystroke.
- [ ] Shareable state: query, filter, and page live in `URLSearchParams` (`?q=`, `?status=`, `?page=`); `history.replaceState` on debounce, initial read from `location.search`. Reloading the window reproduces the same search. Example: `?q=dune&page=2` renders the same list.
- [ ] Skeletons: loading → `SuggestionSkeleton` (`src/features/suggest-content/ui/SuggestionSkeleton.tsx`) matching the `SuggestionTable` grid/rows; never a lone fullscreen spinner. API error → ES fallback + retry (see `error-handling`, `api-client-auth`).
- [ ] ES empty states: no query → first-page suggestions; 0 results → `"No encontramos sugerencias para '<q>'"` + clear filters button. Empty list with no filters → `"Aún no hay sugerencias por procesar"`.
- [ ] List: `SuggestionRow` (`src/features/suggest-content/ui/`) with title, status, and "obtener contenido" action; server-side pagination with `page` in the URL and `total` from the API; controls disabled at both ends.

## Order per file

- `model/useSuggestContent.ts`: `useState query` → `useDebounce` → `useEffect` URL sync → `fetchSuggestions({ q, status, page })` → `{ items, total, page, isLoading, isEmpty, error }`. `ui/*.tsx`: props `{ items: Suggestion[] }`, no fetch.
- `model/filters.ts`: pure, testable `parseFilters(search)` / `toSearchParams(filters)`.

## Naming

- Hooks `useSuggestContent`, `useDebounce`, helper `parseFilters`. Props `query`, `items`, `onQueryChange`, `page`, `onPageChange`. URL params `q`, `status`, `page`.

## Verification

- Type `q` quickly → a single `fetchSuggestions` call (`vitest-unit-testing` test with fake timers); reload `?q=` keeps results; input has a `label` (see `a11y`).
- `grep -r "plugin-http\|miteve-api" src/features/suggest-content` is empty (everything goes through `src/shared/api/miteve-client.ts`).

## Out of scope

- Do NOT define HTTP fetch/retry/auth here. See `api-client-auth`.
- Do NOT define row visuals here. See `tailwind-theming`.
- Do NOT define the "obtain content" pipeline here. See `ffmpeg-upload-jobs`.
- Do NOT define search analytics here. See `docs/architecture.md`.
- Do NOT define FSD layers here. See `srp-audit`.
