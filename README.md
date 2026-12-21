# miteve-desktop

MiTeVe desktop app built with **Tauri 2**. It exposes the **"Solicitar contenido"** tab of the MiTeVe admin panel, where **suggestions** from `miteve-api` are listed and a **local content retrieval pipeline** runs on your machine. The API only covers suggestions and upload; content retrieval itself happens locally.

> Status: initial scaffold (`0.1.0`). Product UI and commands are still under construction; Tailwind v4 is part of the planned stack but is not installed in `package.json` yet.

## Stack

- Tauri 2 (Rust core) + Vite + React 19 + TypeScript + Tailwind v4.
- Node 24 + npm 11; Rust stable.

## Requirements

- **Node 24** and **npm 11**.
- **Rust stable** with your platform toolchain (MSVC on Windows; `build-essential` on Linux).
- **Windows**: WebView2 (included in Windows 11; installed separately on Windows 10).
- **Linux**: Tauri 2 dependencies, including `libwebkit2gtk-4.1-dev`:

```bash
sudo apt-get install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

## Development

```bash
npm install
npm run tauri dev
```

Frontend only (no Tauri window): `npm run dev` (Vite on `http://localhost:1420`).

## Build

```bash
npm run tauri build
```

Installers are written to `src-tauri/target/release/bundle/`: `.msi`/`.exe` on Windows and `.deb`/`.AppImage` on Linux (each built on its native OS, unsigned).

## Structure

```text
src/
  features/        UI features (content requests, suggestions, pipeline)
  shared/          components, Tauri command client, config, utilities
src-tauri/src/
  commands/        Tauri commands exposed to the window
  services/        miteve-api client and local retrieval pipeline
```

Planned structure; see `AGENTS.md`.

## Contributing

See `CONTRIBUTING.md` and `AGENTS.md` for workflow and conventions. Process skills live in `.opencode/skills/`.
