---
name: release
description: Use when publishing a miteve-desktop release on GitHub (no stores) with the version synced across package.json, src-tauri/tauri.conf.json and src-tauri/Cargo.toml, native tauri build installers (.msi/.exe on Windows, .deb/.AppImage on Linux) renamed to fixed asset names, and gh release create vX.Y.Z.
license: MIT
compatibility: opencode
---

# Release - GitHub-only release execution

This skill covers ONLY executing a release on GitHub: version sync check, release branch, native installers, fixed asset names, `gh release create`, and install notes. It does NOT define version policy (`version-tag`) or branch mechanics (`git-flow`).

Trigger phrases: "cut a release", "publish a version", "upload the installers", "create the GitHub release".

Distribution is GitHub Releases only: no Microsoft Store, Flathub, or Snap, and no auto-updater configured. Tauri bundles are built on their native OS (Windows installers on Windows, Linux packages on Linux); installers are not cross-compiled here.

## 1. Version (before anything)

- The version comes ONLY from the release branch bump (see `version-tag`): the same `X.Y.Z` in `package.json`, `src-tauri/tauri.conf.json`, and `src-tauri/Cargo.toml`, with `src-tauri/Cargo.lock` refreshed.
- If any of the three differs, STOP and fix the bump first. Never bump on feature branches.

## 2. Branch flow (see `git-flow`)

1. `develop` is green and has everything to release merged.
2. Create `release/X.Y.Z` from `develop` (exempt from branch naming), push `-u origin`.
3. On the release branch: commit `#<issue> chore(release): bump version X.Y.Z` with the three files in sync.
4. PR `release/X.Y.Z` -> `main` titled exactly `release/X.Y.Z` (`commitlint.yml` requires the PR title to equal the branch name; only checkpoint PRs `develop -> main` and `main -> release/*` are exempt), body per `pr-description`. Merges to `main`/`release/*` need 2 approvals.

## 3. Build installers (on each native OS)

Prerequisites per machine: Node 24 + npm 11; Rust stable with the platform toolchain (MSVC Build Tools on Windows; `build-essential` + `libwebkit2gtk-4.1-dev` and Tauri Linux deps on Linux); `npm ci`.

```bash
npm run tauri build
```

- No code signing is configured in this repo: builds are unsigned. On Windows, SmartScreen may warn on first run; the release notes must say so.
- Outputs under `src-tauri/target/release/bundle/`:
  - Windows: `msi/*.msi` and `nsis/*-setup.exe`.
  - Linux: `deb/*.deb` and `appimage/*.AppImage`.
- Rename each artifact to a FIXED asset name before uploading (same name every version), so `https://github.com/sh4dow18/miteve-desktop/releases/latest/download/<name>` always serves the newest build:
  - `miteve-desktop.msi`
  - `miteve-desktop-setup.exe`
  - `miteve-desktop.deb`
  - `miteve-desktop.AppImage`
- Never upload from `src-tauri/target/` directly with the versioned default names, and never commit installers (target is gitignored).

## 4. Release notes

`--notes-file release-notes.md`, short and user-facing (Spanish), with this shape:

```markdown
## Miteve Desktop X.Y.Z
### Novedades
- ...
### Instalar
- Windows: descargá `miteve-desktop.msi` (o `miteve-desktop-setup.exe`) y ejecutalo. Si SmartScreen advierte, elegí "Más información" → "Ejecutar de todas formas".
- Linux: instalá `miteve-desktop.deb` con `sudo apt install ./miteve-desktop.deb` o ejecutá `chmod +x miteve-desktop.AppImage` y abrilo.
### Requisitos
- Windows 10/11 con WebView2 (incluido en Windows 11).
- Linux: WebKitGTK 4.1 (`libwebkit2gtk-4.1`).
```

Full compare link: `https://github.com/sh4dow18/miteve-desktop/compare/vPREV...vX.Y.Z`.

## 5. Create the release with `gh` (no browser)

Prerequisite: `gh auth status` OK; otherwise STOP and ask the user to run `gh auth login`.

Review version, branch, notes, and assets with the user, and only with explicit OK run:

```bash
gh release create vX.Y.Z --target release/X.Y.Z --title "Miteve Desktop X.Y.Z" --notes-file release-notes.md miteve-desktop.msi miteve-desktop-setup.exe miteve-desktop.deb miteve-desktop.AppImage
```

- Upload only assets built from the release commit; if one OS is missing, say so explicitly in the notes instead of uploading an older build under the fixed name.
- Two valid paths per `AGENTS.md`: GitHub UI or `gh release create` (which creates the tag on GitHub from the target branch). Never `git tag` locally.
- Verify afterwards: `gh release view vX.Y.Z` shows the tag, target, notes, and the expected assets.

## 6. Pre-release checklist (all OK or do not publish)

- [ ] `gh auth status` OK
- [ ] `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` all `X.Y.Z`; `src-tauri/Cargo.lock` refreshed
- [ ] `release/X.Y.Z -> main` PR approved and merged (2 approvals)
- [ ] `npm run build` + `cargo check --manifest-path src-tauri/Cargo.toml` green on the release commit
- [ ] `npm run tauri build` green on Windows and on Linux (unsigned is expected)
- [ ] assets renamed to the fixed names
- [ ] notes reviewed; tag/target reviewed with the user
- [ ] `gh release view vX.Y.Z` verified after upload
- [ ] install tested from the downloaded assets on Windows and Linux

## Out of scope

- Do NOT define version numbers or bump policy here. See `version-tag`.
- Do NOT use Microsoft Store, Flathub, Snap, or any channel other than GitHub Releases.
- Do NOT create local tags with `git tag` or publish without the user's explicit OK.
- Do NOT assume signing or auto-update: neither is configured in this repo.
