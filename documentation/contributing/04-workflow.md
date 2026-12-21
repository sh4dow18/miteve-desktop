# Workflow

> Full development cycle in MiTeVe-Desktop.

---

## Development flow diagram

```text
┌────────┐    ┌────────┐    ┌────────┐    ┌────────┐    ┌────────┐    ┌────────┐    ┌────────┐    ┌────────┐
│ Issue  │───▶│ Branch │───▶│  Code  │───▶│ Commit │───▶│  Push  │───▶│   PR   │───▶│ Review │───▶│ develop│
│ (task) │    │(create)│    │(dev UI │    │ (save) │    │(upload)│    │(create)│    │(review)│    │(update)│
└────────┘    └────────┘    │ +Rust) │    └────────┘    └────────┘    └────────┘    └────────┘    └────────┘
                            └────────┘
```

---

## Release flow diagram

```text
                      develop
                         │
                         │ (every 2-3 weeks)
                         ▼
                     PR to main
                         │
                         ▼
              ┌─────────────────────┐
              │ QA build in tauri   │
              │ dev + installers    │
              └─────────┬───────────┘
                        │
          ┌─────────────┴─────────────┐
          │                           │
          ▼                           ▼
    ┌───────────┐               ┌────────────┐
    │ Approved  │               │ Not approved│
    └─────┬─────┘               └─────┬──────┘
          │                           │
          ▼                           │
 ┌─────────────────┐                  │
 │ release/X.Y.Z   │                  │
 │ (from develop)  │                  │
 └────────┬────────┘                  │
          │                           │
          ▼                           │
    ┌───────────┐                     │
    │  Release  │                     │
    │ on GitHub │                     │
    └───────────┘                     │
                                      │
          ┌───────────────────────────┘
          ▼
 Back to develop to fix and repeat
```

Release = synced `X.Y.Z` + native installers (`.msi`/`.exe` on Windows, `.deb`/`.AppImage`
on Linux) + GitHub Release `vX.Y.Z`. See [Releases](11-releases.md).

---

## Hotfix flow

```text
If there is an error in production:
        │
        ├─── Release is NOT the latest ──▶ Create branch from release/X.Y.Z
        │
        └─── Release IS the latest ─────▶ Create branch from main
                                              │
                                              ▼
                                     ┌─────────────────┐
                                     │ hotfix/X.Y.(Z+1)│
                                     └────────┬────────┘
                                              │
                                              ▼
                                     ┌──────────────┐
                                     │ QA approves  │
                                     └──────┬───────┘
                                            │
                                            ▼
                                   ┌─────────────────┐
                                   │ release/X.Y.(Z+1)│
                                   └─────────────────┘
```

**Example**: if the current release is `1.0.0`, the hotfix creates `1.0.1`.

---

## Detailed steps

### 1. Issue

All work starts with an issue in **GitHub Projects** (`Miteve Desktop`).

- **Bugs**: steps to reproduce (template `bug_report.yml`)
- **Features**: user story `As / I want / So that` (template `feature_request.yml`)
- **Tasks**: general checklist (template `task.yml`)

Every issue records the affected **Objective** area (`Request content, Suggestions, Local
pipeline, Admin/UI, API, Packaging, General`) and who reported it (`MiTeVe Team`, `QA`, `User`).

### 2. Branch

Create a branch from `develop` with the correct naming:

```bash
git checkout develop
git pull origin develop
git checkout -b Feature/123-pipeline-download-queue
```

See [Branching Strategy](05-branching.md).

### 3. Code

- UI in `src/features/*` and `src/shared/*`; Rust in `src-tauri/src/commands/*` and `src-tauri/src/services/*`.
- Follow skills `tauri-ipc`, `local-media-pipeline`, `srp-audit`, `tailwind-theming`.
- React only calls Tauri commands (`invoke`); HTTP and local processing stay in Rust.
- Visible UI text in Spanish; code, comments and docs in English.
- No local database, streaming or player: stay inside the "Solicitar contenido" tab.
- No hardcoded hosts, tokens or keys (config lives in the Rust core).
- Test with `npm run tauri dev` before committing.

### 4. Commit

```bash
git add .
git commit -m "#123 feat(pipeline): add local fetch queue"
```

See [Commit Conventions](06-commits.md).

### 5. Push

```bash
git push origin Feature/123-pipeline-download-queue
```

### 6. Pull Request

Create a PR against `develop` from GitHub.

- **Title**: exact branch name (example: `Feature/123-pipeline-download-queue`)
- **Description**: complete `.github/pull_request_template.md`
  (User Story, Description, Changes Made, How to Test, Acceptance Criteria,
  Screenshots if applicable)

See [Pull Requests](07-pull-requests.md).

### 7. Review

- Checks: CI (`ci.yml`: Node 24, `npm ci`, `npm run build`, `cargo check`),
  Commitlint (`commitlint.yml`), Branch Lint (`branch-lint.yml`).
- On PR open (including drafts), `auto-assign.yml` requests reviewers, sets the assignee
  (when the author is a collaborator), and copies issue labels. Do not set them by hand.
- QA gate: `npm run build` + `cargo check --manifest-path src-tauri/Cargo.toml` green;
  manual test of the affected flow in `npm run tauri dev`; if packaging is touched,
  `npm run tauri build`.

### 8. Merge

After approval and green CI, merge to `develop`.

- Use **Squash and Merge**
- Delete the branch after merging
- Sync local `develop`: `git checkout develop && git pull origin develop`
- No deploy previews: the desktop app is built and run locally

---

## Main branches

| Branch | Purpose |
| ------ | ------- |
| `main` | Latest stable version approved by QA (released via GitHub Releases) |
| `develop` | Base branch for active development |
| `Feature/*` | New features (example: `Feature/123-pipeline-download-queue`) |
| `Fix/*` | Bug fixes (example: `Fix/45-suggestions-empty-response`) |
| `Refactor/*` | Refactoring (example: `Refactor/67-split-pipeline-events`) |
| `Docs/*` | Documentation only |
| `release/*` | Release branch (`release/1.2.0`) for traceability and history |
| `hotfix/*` | Urgent production fix |

---

## Release process

QA tests the candidate PR `develop` -> `main` (checkpoint PR exempt from the branch-name
title rule) and the `release/X.Y.Z` branch against `main`.

### Normal cycle

1. Every **2 to 3 weeks** a PR from `develop` -> `main` is created.
2. QA builds and tests the candidate (`npm run tauri dev`, `npm run tauri build`).
3. **If QA approves**: create `release/X.Y.Z` from `develop`, bump the version in sync
   (see [Versioning](10-versioning.md)), open PR `release/X.Y.Z` -> `main` (2 approvals),
   build native installers and publish the GitHub Release `vX.Y.Z`.
4. **If QA does not approve**: comments -> fixes in `develop` -> new PR -> repeat.

### Release without QA (Alpha)

If by calendar or urgency it ships without QA:

- Version `X.Y.Z-Alpha`, branch `release/X.Y.Z-Alpha`, tag `vX.Y.Z-Alpha` (marked as pre-release).

### Hotfix in production

1. Check whether the problematic release is the latest.
   - Not the latest: branch from the affected `release/X.Y.Z`.
   - Latest: branch from `main`.
2. Create `hotfix/X.Y.(Z+1)`.
3. QA approves the build.
4. Create `release/X.Y.(Z+1)`, bump the version, PR to `main`, and publish `vX.Y.(Z+1)`.

---

## Commit convention

```text
#<issue> <type>(<scope>): <description>
```

```bash
#123 feat(pipeline): add local fetch queue
#456 fix(suggestions): handle empty api response
#789 refactor(pipeline): split job event payloads
#101 docs(qa): update contributing guide
```

Scope is mandatory (project area: `requests|suggestions|pipeline|admin|ui|api|release|qa`).
See [Commit Conventions](06-commits.md).

---

## Quick flow (summary)

```bash
# 1. Update develop
git checkout develop && git pull origin develop

# 2. Create branch
git checkout -b Feature/123-pipeline-download-queue

# 3. Develop and commit
npm run tauri dev
git add . && git commit -m "#123 feat(pipeline): add local fetch queue"

# 4. Verify before pushing
npm run build && cargo check --manifest-path src-tauri/Cargo.toml

# 5. Push
git push origin Feature/123-pipeline-download-queue

# 6. Create PR on GitHub against develop

# 7. After the merge, delete the branch
git branch -d Feature/123-pipeline-download-queue
```
