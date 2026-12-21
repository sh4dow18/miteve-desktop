# Requirements

> Tools, versions and configurations needed to work on MiTeVe-Desktop.

---

## Required tools

| Tool | Minimum version | Purpose |
| ---- | --------------- | ------- |
| Node.js | 24 | Vite + React 19 frontend and Tauri CLI (CI uses Node 24) |
| npm | 11 | Install dependencies (`npm ci`), run scripts (`dev`, `build`, `tauri`) |
| Rust | stable | Tauri 2 core (`src-tauri`), commands and local pipeline |
| Platform toolchain | MSVC Build Tools (Windows) / `build-essential` (Linux) | Link the Rust/Tauri binary |
| Git | Latest version | Version control |

Verify:

```bash
node --version
npm --version
rustc --version
cargo --version
git --version
```

---

## Platform requirements

| Platform | Required |
| -------- | -------- |
| **Windows** | MSVC Build Tools (C++ workload), WebView2 (included in Windows 11; installable on Windows 10), Rust stable |
| **Linux** | `libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev` (same list as CI) |

---

## Recommended tools

| Tool | Purpose |
| ---- | ------- |
| **VS Code** | Main IDE (rust-analyzer + Rust/Tauri extensions) |
| **OpenCode** | AI agent for development; project skills in `.opencode/skills/` |
| **Figma** | UI mockups (link them in issues) |
| **GitKraken / GitHub Desktop** | Graphical Git |

---

## Acceptable alternatives

| Tool | Use |
| ---- | --- |
| GitHub Desktop | Free graphical alternative to GitKraken |
| pnpm / yarn | Local only; CI always uses `npm ci` |
| GitHub Copilot | Alternative to OpenCode as AI agent |

---

## Repository permissions

MiTeVe-Desktop uses the personal repository `sh4dow18/miteve-desktop` with collaborators.

| Role | Permissions |
| ---- | ----------- |
| **Collaborator** | Clone, push to work branches, create PRs, issues |
| **Administrator** (`sh4dow18`) | Everything above + settings, branch protection, releases |

---

## Service access

MiTeVe-Desktop has no local database. Connections and secrets live in the Rust core config
(env overrides + per-user local config file), never in the repo or the frontend.

| Service | Where it is configured | Description |
| ------- | ---------------------- | ----------- |
| `miteve-api` | Rust core config (`api.base-url`) | Suggestions list, login and final upload |
| TMDB | Rust core config (`tmdb.api-key`) | Metadata for the local retrieval pipeline |
| `ffmpeg`, `ffprobe`, `unrar` | Config/PATH (bundled as sidecars in release) | Local transcode, DASH packaging and decompression |

> **Note**: Never commit real `.env*` files, local config overrides, API keys or tokens.
> See skill `conn-secrets`. The JWT from login is stored in the OS keychain/stronghold,
> never in `localStorage` or the repo.

---

## Git configuration

```bash
git --version
git config user.name "Your Name"
git config user.email "your.email@example.com"
```

---

## Environment verification

Before starting development, verify:

- [ ] Node 24 installed (`node --version`)
- [ ] npm 11 installed (`npm --version`)
- [ ] Rust stable installed (`rustc --version`)
- [ ] Windows: WebView2 + MSVC Build Tools; Linux: Tauri dependencies installed
- [ ] `npm ci` runs without errors
- [ ] `npm run tauri dev` opens the desktop window
- [ ] `npm run build` and `cargo check --manifest-path src-tauri/Cargo.toml` pass
- [ ] `ffmpeg` and `unrar` available for the local pipeline (config or PATH)
- [ ] You have access to the repository on GitHub
- [ ] Git is configured with your identity
