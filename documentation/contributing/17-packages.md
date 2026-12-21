# Packages

> Dependencies of MiTeVe-Desktop: npm for the frontend, Cargo for the Rust core, and ffmpeg/unrar sidecars.

---

## Frontend (npm)

`package.json` + `package-lock.json`; install with `npm ci` (Node 24 + npm 11). CI uses the npm cache.

| Package | Version | Use |
| ------- | ------- | --- |
| `react`, `react-dom` | ^19.1.0 | React 19 UI |
| `@tauri-apps/api` | ^2 | `invoke`, events (`listen`) |
| `@tauri-apps/plugin-opener` | ^2 | Open external links |
| `vite` | ^8.0.16 | Dev server + build |
| `@vitejs/plugin-react` | ^6.0.2 | React plugin |
| `typescript` | ~6.0.3 | Type check (`tsc`) |
| `@tauri-apps/cli` | ^2 | `tauri dev` / `tauri build` |
| `@types/react`, `@types/react-dom` | ^19.1.8 / ^19.1.6 | Types |

> Tailwind v4 is part of the planned stack but is not installed in `package.json` yet. Tauri HTTP/shell/keychain plugins are added only when the related feature needs them.

---

## Rust core (Cargo)

`src-tauri/Cargo.toml` + `src-tauri/Cargo.lock` (edition 2024).

| Crate | Version | Use |
| ----- | ------- | --- |
| `tauri` | 2 | Window, commands, events |
| `tauri-plugin-opener` | 2 | Opener plugin |
| `serde`, `serde_json` | 1 | IPC/config serialization |
| `tauri-build` (build) | 2 | Build script |

Release profile: `codegen-units = 1`, `lto = true`, `opt-level = 3`, `panic = "abort"`, `strip = true`.

---

## Sidecars

- `ffmpeg` and `unrar` are intended as `externalBin` in `src-tauri/tauri.conf.json` (planned; not declared
  in the scaffold yet) and are invoked through `tauri-plugin-shell`, never in the webview.
- Resolve `ffmpeg`, `ffprobe` and `unrar` from `PATH` in dev and from the bundle in release; never assume
  they exist on the user's machine.
- Paths and work dir come from the Rust core config; see `local-media-pipeline`, `conn-secrets` and
  [Connections](12-connection-strings.md).

---

## Adding / updating

```bash
npm install <pkg>    # updates package-lock.json
npm run build
# Cargo.toml -> [dependencies] <crate> = "..."
cargo check --manifest-path src-tauri/Cargo.toml
```

- Update the tables above in the same PR; never commit `node_modules/`, `dist/`, `src-tauri/target/` or installers.
- Keep `src-tauri/capabilities/default.json` minimal (`core:default`, `opener:default` today).
