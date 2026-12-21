# Releases

> How to cut GitHub Releases of MiTeVe-Desktop (no stores, unsigned installers).

---

## When

- Every **2-3 weeks**: PR `develop` -> `main` -> QA -> `release/X.Y.Z` (from `develop`) -> PR `release/X.Y.Z` -> `main` -> GitHub Release.
- Hotfix: from `main` (or `release/X.Y.Z` if it is not the latest) -> `hotfix/X.Y.(Z+1)` -> QA -> `release/X.Y.(Z+1)` -> GitHub Release.

---

## Step by step

### 1. Freeze the version

On `release/X.Y.Z`, align the version in `package.json`, `src-tauri/tauri.conf.json` and
`src-tauri/Cargo.toml` (see [Versioning](10-versioning.md)); refresh `src-tauri/Cargo.lock`.
Commit `#<issue> chore(release): bump version X.Y.Z`.

Open PR `release/X.Y.Z` -> `main` titled exactly `release/X.Y.Z` (2 approvals, body per
`pr-description`).

### 2. Build installers (on each native OS)

Prerequisites per machine: Node 24 + npm 11; Rust stable with the platform toolchain
(MSVC Build Tools on Windows; `build-essential` + `libwebkit2gtk-4.1-dev` and Tauri Linux
deps on Linux); `npm ci`.

```bash
npm run tauri build
```

Outputs under `src-tauri/target/release/bundle/`:

| OS | Installers |
| -- | ---------- |
| Windows | `msi/*.msi` and `nsis/*-setup.exe` |
| Linux | `deb/*.deb` and `appimage/*.AppImage` |

- Installers are **unsigned**: Windows SmartScreen may warn on first run (say so in the release notes). No code signing or auto-updater is configured.
- Build on each native OS; installers are not cross-compiled here.
- Rename each artifact to a **fixed asset name** before uploading (same name every version, so `releases/latest/download/<name>` serves the newest build):
  - `miteve-desktop.msi`
  - `miteve-desktop-setup.exe`
  - `miteve-desktop.deb`
  - `miteve-desktop.AppImage`
- Never commit installers (`src-tauri/target/` is gitignored).

### 3. Release QA

- Test on the release commit: `npm run build` and `cargo check --manifest-path src-tauri/Cargo.toml` green.
- Run `npm run tauri dev` and the built installers on Windows and Linux.
- Checklist: login, "Solicitar contenido" tab (suggestions list, request), local pipeline
  (scrape, download, unrar, transcode 1080p/360p, DASH, verify, upload), install/launch,
  no secrets exposed.
- Test install from the downloaded assets on both OS before announcing.

### 4. Release notes

Short and user-facing (Spanish), with this shape:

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

If one OS build is missing, say so explicitly in the notes instead of uploading an older
build under the fixed name.

### 5. Create the release on GitHub

1. GitHub -> Releases -> **Draft a new release** (or `gh release create`).
2. Tag `vX.Y.Z`, target `release/X.Y.Z` (never `git tag` locally).
3. **Generate release notes** -> reorganize by category (`feat`/`fix`/`refactor`/`docs`/`chore`).
4. Add the publication date and the notes above.
5. Attach the renamed installers and publish.

With `gh` (after `gh auth status` is OK and with explicit approval):

```bash
gh release create vX.Y.Z --target release/X.Y.Z --title "Miteve Desktop X.Y.Z" --notes-file release-notes.md miteve-desktop.msi miteve-desktop-setup.exe miteve-desktop.deb miteve-desktop.AppImage
```

Verify afterwards with `gh release view vX.Y.Z` (tag, target, notes and expected assets).

---

## Alpha release (no QA)

If by calendar or urgency it ships without full QA:

- Version `X.Y.Z-Alpha`, branch `release/X.Y.Z-Alpha`, tag `vX.Y.Z-Alpha` (pre-release).
- The next stable release must pass full QA.

---

## Notes

- Distribution is **GitHub Releases only**: no Microsoft Store, Flathub, Snap, or other store; no auto-updater.
- Always build from the release commit; assets must match the tag.
- **Never** create tags from the command line.
- Never commit installers, `.env*` files or secrets.
