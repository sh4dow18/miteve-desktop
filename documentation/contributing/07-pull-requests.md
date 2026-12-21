# Pull Requests

> How to create, review and merge Pull Requests in MiTeVe-Desktop.

---

## Create a PR

Always from the GitHub interface, not via CLI.

1. Push your branch.
2. GitHub -> `Pull requests` -> `New pull request`.
3. Base `develop`, compare your branch.
4. Title = exact branch name.
5. Complete the template and `Create pull request`.

---

## PR title

Must be **the exact branch name**:

```text
Feature/123-pipeline-download-queue
Fix/45-suggestions-empty-response
```

> **Checkpoint exception**: `develop` -> `main` and `main` -> `release/*` do not follow this
> rule (they are syncs). Enforced by `commitlint.yml`.

---

## PR description

It comes pre-filled from `.github/pull_request_template.md`. Do not delete sections.

```markdown
# Pull Request

## User Story

**As** <!-- User role (e.g., administrator) -->
**I want** <!-- Desired feature or action -->
**So that** <!-- Benefit or purpose -->

## Description

<!-- Detailed description of the changes -->

## Changes Made

- <!-- Change 1 -->
- <!-- Change 2 -->

## How to Test

1. <!-- Step 1 -->
2. <!-- Step 2 -->
3. <!-- Step 3 -->

## Acceptance Criteria

- [ ] <!-- Criterion 1 -->
- [ ] <!-- Criterion 2 -->
- [ ] <!-- Criterion 3 -->

## Screenshots (if applicable)

<!-- Attach screenshots or evidence of the change -->
```

| Section | Required |
| ------- | -------- |
| User Story (`As / I want / So that`) | Yes |
| Description | Yes |
| Changes Made (`- `) | Yes |
| How to Test (`1. 2. 3.`) | Yes |
| Acceptance Criteria (`- [ ]`) | Yes |
| Screenshots | If applicable |

Process level, not technical: describe what the administrator can do now and how it flows.

### Example

```markdown
# Pull Request

## User Story

**As** an administrator
**I want** to see pending suggestions next to the local pipeline status
**So that** I only request the content that is missing

## Description

The "Solicitar contenido" tab now lists the suggestions returned by the API and the status of each request in the local pipeline.

## Changes Made

- List of suggestions with request status
- Local pipeline status per request
- Message when the API returns no suggestions

## How to Test

1. Open the app with `npm run tauri dev`
2. Go to the "Solicitar contenido" tab in the admin panel
3. Review the listed suggestions and request one
4. Confirm the request shows its local pipeline status

## Acceptance Criteria

- [ ] Suggestions visible in the tab
- [ ] Request reflected with its status
- [ ] `npm run build` and `cargo check --manifest-path src-tauri/Cargo.toml` pass

## Screenshots (if applicable)

_Add evidence_
```

---

## Review process

### 1. Automatic checks

| Check | Workflow | What it does |
| ----- | -------- | ------------ |
| CI | `ci.yml` | Ubuntu: Node 24, Tauri Linux dependencies, Rust stable, `npm ci`, `npm run build`, `cargo check --manifest-path src-tauri/Cargo.toml` |
| Commitlint | `commitlint.yml` | Validates `#<issue> <type>(<scope>): ...` commits, branch↔commit `#`, `Docs/*` only `docs(<scope>):`, PR title == branch name (except checkpoints) |
| Branch Lint | `branch-lint.yml` | Validates `Type/123-desc` |
| Auto Assign | `auto-assign.yml` | Requests `sh4dow18` as reviewer (if not author), assignee = author (collaborators), copies labels from the linked issue |

The PR is not merged if any check fails.

### 2. Code review

- `develop` requires **1 approval**; `main` / `release/*` require **2**.
- Verify layers (`features -> shared`, React -> `invoke` -> commands -> services), no business
  logic in commands, errors mapped (`error-handling`), no secrets exposed to the frontend,
  visible UI text in Spanish, and scope (only the "Solicitar contenido" tab).

### 3. Feedback

```bash
git add .
git commit -m "#123 fix(pipeline): address review feedback"
git push origin Feature/123-pipeline-download-queue
```

### 4. Approval

After resolving feedback, the reviewer approves.

---

## PR observations

Mandatory standard format (one general comment, not only inline):

```markdown
# Observations (DD Month YYYY HH:MMam/pm)
During the review of the changes made in this Pull Request, the following points that must be addressed were identified.

## [Location / Feature / Screen]

### [Category: User Experience (UX) / UI Design / Architecture / Functionality / Local Pipeline / Code / Security]

- [Description: what was found, what problem it generates and what is expected.]

## [Other Location / Feature]

### [Category]

- [Description.]
```

Common categories in desktop: UX, UI Design (Tailwind tokens/shared primitives), Architecture
(layers, Tauri IPC, capabilities), Functionality, Local Pipeline (scrape/download/transcode/
DASH/upload), Code, Security (secrets, HTTP in Rust).

Rules:

1. One observation per bullet.
2. Always 3 elements: found, problem, expected.
3. Be specific (screen, step, screenshot, failing criterion).
4. No vagueness (`does not work`, `review this`).
5. No observations -> approve directly. With observations -> do not approve until re-validated.

---

## Merge a PR

### Method: Squash and Merge

1. Verify approvals (1 in `develop`, 2 in `main`/`release/*`).
2. `Squash and merge` -> confirm message -> delete branch.

```bash
git checkout develop
git pull origin develop
git branch -d Feature/123-pipeline-download-queue
```

---

## PR size

| Size | Lines | Example |
| ---- | ----- | ------- |
| Small | 1-100 | Fix pipeline job state |
| Medium | 100-500 | Feature in "Solicitar contenido" |
| Large | 500+ | Pipeline refactor (avoid; split) |

Keep PRs small. If large, split it.

---

## Common mistakes

| Mistake | Solution |
| ------- | -------- |
| PR against wrong branch | Close and reopen against `develop` |
| Dirty commits | Squash and Merge |
| PR without issue | Create issue first |
| Conflicts | Resolve before merging |
| CI build fails | Run `npm run build` locally |
| CI `cargo check` fails | Run `cargo check --manifest-path src-tauri/Cargo.toml` locally |
| Linux-only CI failure | Install the Tauri dependencies from [Requirements](01-requirements.md) |
