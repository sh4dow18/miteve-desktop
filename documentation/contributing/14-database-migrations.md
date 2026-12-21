# Database Migrations

> Desktop has no schema or migrations; local state evolves through versioned config keys, not DDL.

---

## Scope

- No database, ORM, migration tool or DDL lives in this repo (scope is the "Solicitar contenido" tab;
  no local database).
- Schema changes for suggestions, reports and upload live in `miteve-api`; coordinate them there with
  the DB owner (`sh4dow18`).

---

## Local equivalents

| Change | How it is handled |
| ------ | ----------------- |
| New config key | Add it in its section of the Rust core config: `api` → `tmdb`/`lamovie` → anime fallbacks → `ffmpeg`/`archive`/`upload` → timeouts |
| Renamed/removed config key | Treat as breaking: document it in the PR and release notes; keep safe `${VAR:default}` defaults |
| Persisted job state shape | Keep persisted job state backward-compatible across releases |
| Provider flags | Env overrides (`JKANIME_ENABLED`, ...), never hardcoded URLs |

- Config keys use `lowercase.dot`; env overrides use `UPPER_SNAKE`; never commit real values. See `conn-secrets`.

---

## Rules

- Do not add a local database, ORM or migration tooling without an explicit issue changing project scope.
- Never run or propose DDL against `miteve-api` from this repo; follow [Connections](12-connection-strings.md)
  and the API repo process.
- Config changes ship with the next GitHub release; there is no migration step on user machines.

See [Backup](13-database-backup.md), [Deployments](15-deployments.md) and [FAQ](21-faq.md).
