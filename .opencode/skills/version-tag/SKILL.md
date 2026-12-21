---
name: version-tag
description: Use when bumping versions in miteve-desktop to keep package.json, src-tauri/tauri.conf.json and src-tauri/Cargo.toml in sync and cut release tags safely.
license: MIT
compatibility: opencode
---

# Version Tag - versioning only

This skill covers ONLY version numbers and tags. It does NOT cover git branch naming, build commands, or publishing (`release`).

## Order

1. Single version truth `X.Y.Z` (semver), synced across three places:
   - `package.json` → `"version"`.
   - `src-tauri/tauri.conf.json` → `"version"`.
   - `src-tauri/Cargo.toml` → `[package] version`.
2. Bump only on `release/X.Y.Z` or `hotfix/*`; never on `Feature/*`, `Fix/*`, `Refactor/*`, `Docs/*` branches.
3. Atomic bump in all three files with the same `X.Y.Z`, commit `#<issue> chore(release): bump version X.Y.Z`, and refresh `src-tauri/Cargo.lock` with `cargo check --manifest-path src-tauri/Cargo.toml`.
4. No split `UserVersion`/`TechVersion` here (that belongs to miteve-web): the visible and technical number are the same `X.Y.Z`. If the UI shows the version, read it with `getVersion()` from `@tauri-apps/api/app` (source: `tauri.conf.json`), never hardcoded.
5. Verify after the bump: `npm run build` and `cargo check --manifest-path src-tauri/Cargo.toml` green; packaging (`npm run tauri build`) belongs to `release`.
6. Tags/releases `vX.Y.Z` ONLY from the GitHub UI or `gh release create` on `release/X.Y.Z`, never local `git tag`. Tagging a broken build is forbidden: green build first.

## Naming

- `X.Y.Z` semver (e.g. `0.1.0`), identical in all three files. Release branch: `release/X.Y.Z`. Tag/release: `vX.Y.Z`.

## Example synced state

```json
// package.json
"version": "0.1.0"
// src-tauri/tauri.conf.json
"version": "0.1.0"
```

```toml
# src-tauri/Cargo.toml
[package]
version = "0.1.0"
```

## Verification

- `package.json` == `tauri.conf.json` == `Cargo.toml` (`X.Y.Z`); `Cargo.lock` refreshed; build + cargo check clean; tag created only from GitHub.

## Out of scope

- Do NOT decide branch names here. See `git-flow`.
- Do NOT run packaging or publish the release here. See `release`.
