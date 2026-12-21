---
name: api-client-auth
description: Use when wiring tauri-plugin-http, JWT token storage, role guards, or API host config in miteve-desktop.
license: MIT
compatibility: opencode
---

# API Client Auth — network + auth only

This skill covers ONLY the frontend HTTP client (`tauri-plugin-http`, no CORS) + JWT/role parity with `miteve-api/SecurityConfig`. It does NOT cover UI, keychain/stronghold internals, or secret values. The Miteve API is used only for the suggestions list and the final upload.

## Rules

- Single HTTP wrapper: `src/shared/api/miteve-client.ts` over `fetch` from `@tauri-apps/plugin-http` (runs on the Rust side, avoids CORS). Base URL comes from Rust core config (`get_api_base_url` command reading `src-tauri/src/services/config.rs`); never hardcode `https://miteve.ddnsfree.com` or `localhost` in TS. Raw `window.fetch`/`axios` in features is forbidden.
- JWT: login returns the JWT in the response `Authorization` header; the wrapper captures it and calls `invoke("save_token", { token })` (keychain/stronghold, entry `miteve_token`). For authenticated requests the wrapper gets the token via `invoke("get_token")` and sets `Authorization: Bearer <token>`; the token is never stored in `localStorage`/persistent state and never logged. On 401: one refresh attempt (if miteve-api exposes it), then `invoke("clear_token")` + `auth:logged-out` event:
  ```ts
  // src/shared/api/http-client.ts
  import { fetch as tauriFetch } from "@tauri-apps/plugin-http";
  import { invoke } from "@tauri-apps/api/core";

  export async function httpFetch(path: string, init: RequestInit = {}, auth = true): Promise<Response> {
    const baseUrl = await invoke<string>("get_api_base_url");
    const headers = new Headers(init.headers);
    if (auth) {
      const token = await invoke<string | null>("get_token");
      if (token) headers.set("Authorization", `Bearer ${token}`);
    }
    const res = await tauriFetch(`${baseUrl}${path}`, { ...init, headers });
    if (res.status === 401) {
      await invoke("clear_token");
      window.dispatchEvent(new Event("auth:logged-out"));
    }
    return res;
  }
  ```
- Role parity: privileges mirror miteve-api; `read-admin-page` enables the "solicitar contenido" tab AND the call (`fetchSuggestions` requires the header). Never gate admin by hiding the tab only — guard both the view and the call; the backend validates too.
- Init/`!init` parity: public miteve-api endpoints (`SecurityConfig` permitAll) are marked in the wrapper with `{ auth: false }` and an explicit `PUBLIC_PATHS` allow-list mirroring the API's. Changing the allow-list requires reviewing `miteve-api/SecurityConfig` first.
- CORS/host: `tauri-plugin-http` skips CORS preflight; the base URL is Rust core config (dev/prod), never a literal in TS. The TMDB key exists only in Rust config (see `tmdb-client`).
- No secrets in git: token runtime-only (keychain/stronghold), API keys only in Rust core config. See `docs/security.md`.

## Out of scope

- Do NOT define layers/placement here. See `srp-audit`.
- Do NOT define UI guards or screens here. See `auth-client`.
- Do NOT define error-to-toast mapping here. See `error-handling`.
- Login is a native React form calling the miteve-api endpoint; embedding an external browser/iframe for authentication is forbidden.
