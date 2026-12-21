---
name: vitest-unit-testing
description: Use when writing or modifying frontend unit tests in miteve-desktop with vitest plus RTL and jsdom, covering data hooks and shared lib with 80 percent domain coverage.
license: MIT
compatibility: opencode
---

# Vitest Unit Testing — RTL + jsdom only

This skill covers ONLY frontend unit/component tests with `vitest` + `@testing-library/react` + `jsdom`. It does NOT cover Rust tests (`cargo test`, see `desktop-testing`), E2E, build/deploy, or pipeline logic.

## Actionable checklist

- [ ] Base config intact: `vitest.config.ts` (environment `jsdom`, setup `vitest.setup.ts` with `@testing-library/jest-dom`). Do not switch to `node` for UI tests.
- [ ] Pure hooks first: `src/features/suggest-content/model/useSuggestContent.ts`, `src/features/obtain-content/model/useObtainContent.ts`, `src/features/login/model/useLogin.ts`. Mock `src/shared/api/miteve-client.ts` and `@tauri-apps/api/core` (`invoke`) with `vi.mock`, never real network or real Rust core.
- [ ] Hooks with `renderHook` + `act`: `useSuggestContent` (300ms debounce, pagination, stale `requestId`), `useObtainContent` (2s→5s→15s backoff, stop on `done/error`, `job://progress` event), `useLogin`. Example: advance timers for debounce/backoff before `expect`.
- [ ] Tauri invoke: `vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))`; return typed fixtures (`JobStatus`, `Suggestion`, `Session`), not `any`. Polling tests use `vi.useFakeTimers()` + `vi.advanceTimersByTimeAsync`.
- [ ] Pure components with RTL: `src/shared/ui/*`, `src/features/obtain-content/ui/SourceModal.tsx`, `src/features/suggest-content/ui/SuggestionTable.tsx`. Assert by accessible role/text (`getByRole`, `getByText`), never by Tailwind class.
- [ ] 80% coverage in domains: `features/suggest-content/model`, `features/obtain-content/model`, `features/login/model`, `shared/lib`. Run `npx vitest run --coverage` and raise only those paths if the global drops because of legacy code.
- [ ] Canonical command: `npx vitest run` (CI). `npx vitest` watch is local only. New co-located test: `model/__tests__/useObtainContent.test.ts(x)` or next to the module as `*.test.ts`.

## Order per file

- Test: `vitest` imports (`describe/it/expect/vi`) → RTL → module under test via `@/` → `vi.mock` calls at top → `describe` per function/hook → `it` happy path + edge + error.
- Client mock: `vi.mock('@/shared/api/miteve-client', () => ({ fetchSuggestions: vi.fn() }))`; return a typed fixture `Suggestion[]`, not `any`.

## Naming

- Files `*.test.ts` (logic) / `*.test.tsx` (UI). `describe` = module name (`useObtainContent`), `it` = behavior (`stops polling on done`).
- Fixtures in `__fixtures__/` or inline typed (`mockSuggestion: Suggestion`, `jobFixture`). No giant unreviewed snapshots.

## Verification

- `npx vitest run` 0 failures; `npx vitest run --coverage` ≥ 80% in the 4 listed domains.
- `grep -r "fetch(" src/**/*.test.*` makes no real network call; all IO (HTTP plugin, invoke) is mocked.
- `npm run build` stays green after adding tests.

## Out of scope

- Do NOT write Rust tests here. See `desktop-testing`.
- Do NOT define FSD placement here. See `srp-audit`.
- Do NOT define formatting here. See `docs/architecture.md`.
- Do NOT define the ffmpeg/upload pipeline here. See `ffmpeg-upload-jobs`.
- Do NOT define the TMDB client here (only mock the command). See `tmdb-client`.
