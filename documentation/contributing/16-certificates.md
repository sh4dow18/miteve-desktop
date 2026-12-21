# Certificates

> Desktop ships unsigned builds and stores no certificates; TLS and JWT belong to the API and keychain.

---

## Signing status

- No code signing is configured: Windows `.msi`/`.exe` and Linux `.deb`/`.AppImage` are unsigned.
- Windows SmartScreen may warn on first run; release notes must tell users how to continue.
- No `.pfx`/`.p12`/keystore or certificate password lives in this repo or in CI. If signing is added
  later, keep secrets outside the repo and document the flow here.

---

## Runtime trust (equivalents)

| Topic | How the desktop handles it |
| ----- | -------------------------- |
| TLS to `miteve-api` | Handled by the API/reverse proxy; desktop calls HTTPS through `tauri-plugin-http` in Rust and never bundles a CA |
| Host configuration | `api.base-url` in the Rust core config, never hardcoded in TS (see [Connections](12-connection-strings.md)) |
| Auth | JWT from the login `Authorization` header stored in keychain/stronghold (`miteve_token`), sent as `Bearer` only by the HTTP wrapper; no client certificates |
| Runtime dependencies | Windows: WebView2 (included in Windows 11, installable on Windows 10); Linux: `libwebkit2gtk-4.1-dev` and Tauri deps |

See `api-client-auth`, `auth-client`, `auth-server` and [Deployments](15-deployments.md).
