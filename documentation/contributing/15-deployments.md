# Deployments

> There is no server to deploy: "deploy" means building native installers on each OS and publishing GitHub Releases.

---

## Channels

| Channel | What | Notes |
| ------- | ---- | ----- |
| GitHub Releases | Windows `.msi`/`.exe`, Linux `.deb`/`.AppImage` | Only distribution channel; no Microsoft Store, Flathub or Snap |
| Auto-update | None | Not configured; users download the new release |

---

## Build per OS

Prerequisites per machine: Node 24 + npm 11; Rust stable with the platform toolchain (MSVC Build
Tools on Windows; `build-essential` + `libwebkit2gtk-4.1-dev` and Tauri Linux deps on Linux); `npm ci`.

```bash
npm run tauri build
```

Outputs under `src-tauri/target/release/bundle/`:

| OS | Artifacts | Fixed release asset names |
| -- | --------- | ------------------------- |
| Windows | `msi/*.msi`, `nsis/*-setup.exe` | `miteve-desktop.msi`, `miteve-desktop-setup.exe` |
| Linux | `deb/*.deb`, `appimage/*.AppImage` | `miteve-desktop.deb`, `miteve-desktop.AppImage` |

- Build on the native OS (no cross-compilation here).
- Rename each artifact to the fixed name so
  `https://github.com/sh4dow18/miteve-desktop/releases/latest/download/<name>` always serves the newest build.

---

## Release flow

```text
develop ──▶ release/X.Y.Z ──▶ PR to main (2 approvals) ──▶ build on Windows + Linux ──▶ gh release create vX.Y.Z
```

1. Version synced in `package.json`, `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml` (+ refreshed
   `src-tauri/Cargo.lock`) only on `release/X.Y.Z`/`hotfix/*` (see [Versioning](10-versioning.md) and `version-tag`).
2. Merge `release/X.Y.Z` -> `main` per [Releases](11-releases.md); run `npm run build` +
   `cargo check --manifest-path src-tauri/Cargo.toml` on the release commit.
3. Build and rename the assets on Windows and Linux.
4. Publish from `release/X.Y.Z` with `gh release create vX.Y.Z --target release/X.Y.Z --title "Miteve Desktop X.Y.Z" --notes-file release-notes.md ...`
   (or the GitHub UI). Never create tags locally with `git tag`.
5. Verify with `gh release view vX.Y.Z`.

---

## Notes

- Builds are unsigned: SmartScreen may warn on Windows and the release notes must say so. See [Certificates](16-certificates.md).
- Requirements to state in the notes: Windows 10/11 with WebView2 (included in Windows 11); Linux with WebKitGTK 4.1.
- Run the `release` skill checklist before publishing; installers are never committed.
