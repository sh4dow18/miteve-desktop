# Commit Conventions

> Format, types and best practices for commit messages in MiTeVe-Desktop.

---

## Message format

```text
#<issue> <type>(<scope>): <description>
```

Scope is **mandatory**; use a project area (`requests|suggestions|pipeline|admin|ui|api|release|qa`).
The description is lowercase English.

### Examples

```text
#78 feat(requests): add status filter
#90 fix(admin): avoid duplicate suggestion fetch
#123 feat(pipeline): add local fetch queue
#45 fix(suggestions): handle empty api response
#101 docs(qa): update contributing guide
```

---

## Commit types

| Type | Purpose | Example |
| ---- | ------- | ------- |
| `feat` | New feature | `#78 feat(requests): add status filter` |
| `fix` | Bug fix | `#90 fix(admin): avoid duplicate suggestion fetch` |
| `refactor` | Refactoring without behavior change | `#67 refactor(pipeline): split job event payloads` |
| `docs` | Documentation changes | `#101 docs(qa): update contributing guide` |
| `style` | Formatting changes (no code behavior change) | `#102 style(ui): apply Tailwind formatting` |
| `test` | Add or modify tests | `#103 test(pipeline): add ffmpeg arg builder tests` |
| `chore` | Maintenance tasks | `#104 chore(release): bump version 0.1.0` |

---

## Rules

### 1. Always include the issue number

Bad: `feat(pipeline): add queue`. Good: `#123 feat(pipeline): add local fetch queue`.

### 2. One commit = one logical change

Bad: `#123 feat(pipeline): add queue and fix upload bug`.
Good: `#123 feat(pipeline): ...` + `#124 fix(pipeline): ...` separately.

### 3. Descriptive message

Bad: `#45 fix(suggestions): change code`. Good: `#45 fix(suggestions): handle empty api response`.

### 4. In English

Commit messages are in English for consistency.

### 5. No trailing period

Bad: `#123 feat(pipeline): add local fetch queue.` Good: `#123 feat(pipeline): add local fetch queue`.

### 6. Lowercase after type/scope and mandatory scope

```text
#123 feat(pipeline): add local fetch queue
```

---

## Automatic validation

| Where | File | When | What it validates |
| ----- | ---- | ---- | ----------------- |
| Remote (GitHub) | `.github/workflows/commitlint.yml` | On PR create/update | Format, branch↔commit `#` correlation, `Docs/*` only `docs(<scope>):`, PR title == branch name (except checkpoints) |

This repo has no local hooks: CI is the gate (see skill `git-flow`).

If the branch or the message does not comply, the PR is blocked. On `Fix/123-task` only
`#123 ...` is allowed. On `Docs/123-...` only `docs(<scope>): ...` is allowed.

GitHub auto-generated Squash and Merge subjects (`Type/123-desc (#PR)`) and `Merge ...`
commits are also accepted by `commitlint.yml`.

If you see a rejected commit/PR:

```bash
# Bad: no #
git commit -m "fix suggestions"

# Bad: another issue on the branch
git commit -m "#83 fix(suggestions): task"   # on Fix/123-task expects #123

# Bad: Docs/* with another type
git commit -m "#123 feat(admin): docs"       # on Docs/123-... only docs(<scope>):

# Good
git commit -m "#123 fix(suggestions): handle empty api response"
git commit -m "#123 docs(qa): update contributing guide"
```

---

## Project examples

```text
#78 feat(requests): add status filter
#90 fix(admin): avoid duplicate suggestion fetch
#123 feat(pipeline): add local fetch queue
#45 fix(suggestions): handle empty api response
```

---

## What NOT to commit

| File / Folder | Reason |
| ------------- | ------ |
| `node_modules/` | npm dependencies |
| `dist/`, `dist-ssr/` | Vite build output |
| `src-tauri/target/` | Rust/Tauri build artifacts and installers |
| `src-tauri/gen/schemas/` | Generated Tauri schemas |
| `.env`, `.env.*` (except `.env.example`) | Real config and secrets |
| Local config overrides / keychain exports | Hosts, TMDB key, tokens |
| `*.msi`, `*.exe`, `*.deb`, `*.AppImage` | Generated installers |
| `logs/`, `*.log` | Local logs |
| `.vscode/*` (except `extensions.json`), `.idea/`, `*.local` | Local editor config |

---

## Verify before committing

- [ ] `npm run build` passes
- [ ] `cargo check --manifest-path src-tauri/Cargo.toml` passes
- [ ] `cargo fmt --manifest-path src-tauri/Cargo.toml` applied and no new clippy warnings
- [ ] The message follows `#<issue> <type>(<scope>): <desc>` in English
- [ ] The `#` matches the branch
- [ ] No sensitive files or generated artifacts included
- [ ] Scope stays inside the "Solicitar contenido" tab: no local database, streaming or player
