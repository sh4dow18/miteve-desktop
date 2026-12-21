---
name: desktop-testing
description: Use when adding tests in miteve-desktop — vitest plus RTL for React/TS hooks and components, cargo test for Rust services and commands, fixtures, coverage.
license: MIT
compatibility: opencode
---

# Desktop Testing — vitest + cargo test only

This skill covers ONLY testing. It does NOT cover manual QA (`docs/qa.md`), error surfacing (`error-handling`), or API scope (`api-client-auth`).

## 1. Pyramid (what goes where)

- Frontend (`src/**/__tests__/`, `vitest` + RTL + jsdom): ALL hooks/models in `src/features/suggest-content/model`, `src/features/obtain-content/model`, `src/features/login/model`, and helpers in `src/shared/lib`. Mock `src/shared/api/miteve-client.ts` and `@tauri-apps/api/core` (`invoke`).
  ```ts
  // src/features/obtain-content/model/__tests__/useObtainContent.test.ts
  vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
  it("updates progress and stops on done", async () => {
    vi.mocked(invoke).mockResolvedValue(jobFixture({ status: "done", progress: 100 }));
    const { result } = renderHook(() => useObtainContent("job-1"));
    await act(async () => { await vi.advanceTimersByTimeAsync(2_000); });
    expect(result.current.status).toBe("done");
    expect(invoke).toHaveBeenCalledWith("get_job", { jobId: "job-1" });
  });
  ```
- Rust (`cargo test`, inline `#[cfg(test)] mod tests` or `src-tauri/tests/`): pure services in `src-tauri/src/services/*` — scraper parsers (TMDB/lamovie/anime fallback) against JSON/HTML fixtures, `ffmpeg` arg building (1080p/360p/DASH), job state machine (`queued→running→done/error`), idempotency, DASH manifest verification, `unrar`/downloads with fakes. Outbound HTTP mocked (wiremock/mockito); never real network or a real `TMDB_API_KEY`.
  ```rust
  // src-tauri/src/services/verify.rs
  #[test]
  fn invalid_mpd_fails_without_panic() {
      let result = verify_dash_manifest(r#"<MPD></MPD>"#);
      assert!(matches!(result, Err(AppError::Verify(_))));
  }
  ```
- Desktop integration: the command ↔ frontend contract (`src-tauri/src/commands/*` and `src/shared/api/miteve-client.ts`) is covered with the same payload fixture on both sides. Manual smoke `npm run tauri dev` on the touched flow; tests requiring real `ffmpeg`/`unrar` are marked `#[ignore]` or run as a manual job, never in CI by default.

## 2. Naming

- Frontend: `<module>.test.ts(x)` co-located in `__tests__/` (`model/__tests__/useSuggestContent.test.ts`).
- Rust: inline `#[cfg(test)] mod tests` in `src-tauri/src/services/<module>.rs`; integration in `src-tauri/tests/<flow>.rs`.
- Fixtures: `src/**/__fixtures__/` typed in TS, `src-tauri/tests/fixtures/` in Rust (TMDB JSON, lamovie HTML, valid/broken MPD, short sample); uppercase `QA_*` (`QA_SUGGESTIONS`, `QA_JOB_DONE`); never real user data or PII.

## 3. Order (actionable checklist)

1. New hook/model in `src/features/*/model` → vitest test first (red → green).
2. New Rust service (`scraper`, `ffmpeg`, `verify`, `jobs`, `upload`) → `#[test]` with fixture/fake first; no network.
3. Command change (`src-tauri/src/commands/*`) → service test + frontend wrapper test with the same payload.
4. `npx vitest run` green → `cargo test --manifest-path src-tauri/Cargo.toml` green → manual smoke `npm run tauri dev` on the touched flow.
5. Coverage: `npx vitest run --coverage` ≥ 80% in `features/*/model` + `shared/lib`; Rust `cargo llvm-cov` ≥ 70% in `services/{jobs,ffmpeg,verify,upload}`, never below baseline.

## 4. Verification

- [ ] `suggest-content` hooks (debounce, pagination, `requestId`) and `obtain-content` hooks (backoff, `done/error`, `job://progress` event) have happy-path + edge + error tests.
- [ ] Rust services pass `cargo test` with no real network and no real TMDB key (fixtures/fakes).
- [ ] Jobs: `queued→running→done/error` transitions and `fileId+perfil` idempotency are covered.
- [ ] Fixtures use `QA_*`, zero PII, zero calls to real miteve-api/TMDB in tests.

## Out of scope

- Do NOT define adversarial manual QA here. See `docs/qa.md`.
- Do NOT define error/toast mapping here. See `error-handling`.
- Do NOT mock the service under test with its own logic: Rust services are tested with real fixtures (JSON/HTML/MPD) and IO fakes.
