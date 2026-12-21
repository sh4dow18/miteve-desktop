# GitHub Configuration (.github/)

> What is in `.github/`, what each file is for, and how it is configured in MiTeVe-Desktop.

---

## Structure

```text
.github/
├── pull_request_template.md      # PR template (user story + changes)
├── ISSUE_TEMPLATE/
│   ├── config.yml                # Blocks blank issues + link to CONTRIBUTING
│   ├── bug_report.yml            # Report a Bug (label Bug + objective)
│   ├── feature_request.yml       # Request a Feature (label Request)
│   └── task.yml                  # Create a Task (no label)
└── workflows/
     ├── ci.yml                   # Robot: npm ci + build + cargo check
     ├── commitlint.yml           # Robot: commits + PR title
     ├── branch-lint.yml          # Robot: branch name
     └── auto-assign.yml          # Robot: reviewer + assignee + labels
```

---

## Pull Request Template

`.github/pull_request_template.md`: user story (`As/I want/So that`), description, changes made,
how to test, acceptance criteria, screenshots (if applicable). No extra device sections; the
template matches [Pull Requests](07-pull-requests.md).

---

## Issue Templates

| Form | Label | Key fields |
| ---- | ----- | ---------- |
| Bug | `Bug` | description, steps to reproduce, expected, actual, **objective** (required), reported by, **screenshots** (required) |
| Feature | `Request` | user story, As, I Want, So That, description, acceptance criteria, objective, reported by, mockups (optional) |
| Task | (no label) | description, tasks, objective, reported by |

**Objectives**: Request content, Suggestions, Local pipeline, Admin/UI, API, Packaging, General.

**Reported by**: MiTeVe Team, QA, User.

---

## Workflows

### `ci.yml` — builds the project

`push`/`pull_request` triggers on `develop`/`main`. On `ubuntu-latest`: Node 24 (npm cache) +
Tauri Linux dependencies (`libwebkit2gtk-4.1-dev`, `build-essential`, ...) + Rust stable with
Rust cache → `npm ci` → `npm run build` → `cargo check --manifest-path src-tauri/Cargo.toml`.
Builds are unsigned; installers are not produced in CI.

### `commitlint.yml` — commits and title

Validates `#<issue> <type>(<scope>): <desc>` + branch↔commit correlation + `Docs/*` only
`docs:` + PR title = branch (except checkpoints `develop → main`, `main → release/*`).
GitHub Squash and Merge subjects (`Type/123-desc (#PR)`) and `Merge ...` commits are accepted.

### `branch-lint.yml` — branch name

Regex `^(Feature|Fix|Refactor|Docs)/[0-9]+-[a-z0-9-]+$`, exempt `main`/`develop`/`release/*`/`hotfix/*`;
tag pushes are skipped.

### `auto-assign.yml` — automatic assignment

When a PR is opened, reopened or marked ready for review: reviewer **`sh4dow18`** (unless they
are the author), assignee = author (collaborators only, since the repo is public), and copies
the **labels** from the issue linked by the branch (`Type/123-desc`).

---

## Project board (manual)

There is no workflow for the board. The **`Miteve Desktop`** Project (#11) was copied from
`Miteve APK` with fields Priority, Size, Estimate, Start date and Target date. Keep
**Auto-add** enabled as in VIMAX 18 (Project → `...` → Workflows → Auto-add to project), so
issues/PRs enter the board on their own without automation in this repo.
