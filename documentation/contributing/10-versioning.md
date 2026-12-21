# Versioning

> How to manage `X.Y.Z` in MiTeVe-Desktop, in sync with miteve-web and miteve-api.

---

## Where the version lives

Single version truth `X.Y.Z` (SemVer), identical in three places:

| Field | File | Example |
| ----- | ---- | ------- |
| `version` | `package.json` | `"0.1.0"` |
| `version` | `src-tauri/tauri.conf.json` | `"0.1.0"` |
| `[package] version` | `src-tauri/Cargo.toml` | `"0.1.0"` |

Refresh `src-tauri/Cargo.lock` after the bump (`cargo check --manifest-path src-tauri/Cargo.toml`).

---

## Sync rules (see `version-tag`)

1. The same `X.Y.Z` in all three files; no split UserVersion/TechVersion in this repo.
2. Change the version **only** on `release/X.Y.Z` or `hotfix/*` branches, never on `Feature/*`, `Fix/*`, `Refactor/*`, or `Docs/*`.
3. Atomic bump in all three files + `Cargo.lock`, committed as `#<issue> chore(release): bump version X.Y.Z`.
4. If the UI shows the version, read it with `getVersion()` from `@tauri-apps/api/app` (source: `tauri.conf.json`), never hardcoded.
5. Tags/releases `vX.Y.Z` only from the GitHub UI or `gh release create` on `release/X.Y.Z` (see [Releases](11-releases.md)), never local `git tag`.
6. Tagging a broken build is forbidden: green build first (`npm run build` + `cargo check`).

| Change | Version | Branch |
| ------ | ------- | ------ |
| Fix | `0.1.0` -> `0.1.1` | `hotfix/0.1.1` |
| Feature | `0.1.1` -> `0.2.0` | `release/0.2.0` |
| Breaking | `0.2.0` -> `1.0.0` | `release/1.0.0` |

---

## Verification

```bash
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
# package.json == src-tauri/tauri.conf.json == src-tauri/Cargo.toml (X.Y.Z); Cargo.lock refreshed
```

---

## Common errors

| Error | Solution |
| ----- | -------- |
| Three files out of sync | Align `package.json`, `tauri.conf.json` and `Cargo.toml` to the same `X.Y.Z` |
| `Cargo.lock` still shows the old version | Run `cargo check --manifest-path src-tauri/Cargo.toml` and commit the updated lock |
| Version bumped on a feature branch | Revert; bump only on `release/X.Y.Z` or `hotfix/*` |
| Tag created locally | Delete it and create it only from GitHub UI / `gh release create` |
