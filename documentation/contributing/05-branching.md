# Branching Strategy

> Naming convention and branching flow in MiTeVe-Desktop.

---

## Base branch

The main development branch is **`develop`**. `main` is stable (GitHub Releases).
All work branches start from `develop` and merge back into it.

```text
develop ─────●─────●─────●─────●─────●─────●─────●──────
               \         /       \         /
                ●───────●         ●───────●
            Feature/123        Fix/456
```

---

## Naming convention

### General format

```text
Type/<issue>-short-description
```

### Branch types

| Type | Purpose | Example |
| ---- | ------- | ------- |
| `Feature/` | New features | `Feature/123-pipeline-download-queue` |
| `Fix/` | Bug fixes | `Fix/45-suggestions-empty-response` |
| `Refactor/` | Code refactoring | `Refactor/67-split-pipeline-events` |
| `Docs/` | Documentation only | `Docs/88-update-contributing-desktop` |

> **Docs note**: on `Docs/123-...` branches only `#123 docs(scope): ...` commits are allowed.

### Naming rules

1. **Always include the issue number**: makes tracking easy.
2. **Short description**: maximum 4-5 words.
3. **Separator**: hyphen `-` between words.
4. **No special characters**: only letters, numbers and hyphens.
5. **Lowercase**: the description is lowercase.

### Project examples

```text
Feature/123-pipeline-download-queue
Fix/45-suggestions-empty-response
Refactor/67-split-pipeline-events
Docs/88-update-contributing-desktop
Fix/90-admin-duplicate-suggestion-fetch
Feature/78-requests-status-filter
```

---

## Create a branch

```bash
git checkout develop
git pull origin develop
git checkout -b Feature/123-pipeline-download-queue
git branch
```

It should show `* Feature/123-pipeline-download-queue`.

---

## Sync with develop

```bash
git checkout develop
git pull origin develop
git checkout Feature/123-pipeline-download-queue
git merge develop
```

Or with rebase:

```bash
git checkout Feature/123-pipeline-download-queue
git rebase develop
```

---

## After the merge

```bash
git checkout develop
git pull origin develop
git branch -d Feature/123-pipeline-download-queue
git push origin --delete Feature/123-pipeline-download-queue
```

---

## Automatic validation

Same regex `^(Feature|Fix|Refactor|Docs)/[0-9]+-[a-z0-9-]+$`:

| Where | File | When it validates |
| ----- | ---- | ----------------- |
| Remote (GitHub) | `.github/workflows/branch-lint.yml` | On every `create`/`push`/`pull_request` |
| Remote (GitHub) | `.github/workflows/commitlint.yml` | On PR creation/update (branch format + branch↔commit correlation) |

> This repo has no local hooks: CI is the gate. See skill `git-flow`.

```bash
^(Feature|Fix|Refactor|Docs)/[0-9]+-[a-z0-9-]+$
# Valid:   Feature/123-pipeline-download-queue
# Invalid: feature/123-pipeline (lowercase type), Feature/pipeline (missing 123), Feature/#123-pipeline (with #)
```

Exempt: `main`, `develop`, `release/*`, `hotfix/*`. Also the commit's `#` must match the
branch's `#`. See [Commits](06-commits.md).

Rename without losing commits:

```bash
git branch -m Old New && git push -u origin New && git push origin --delete Old
```

If a PR already exists, open a new one after renaming.

---

## Protected branches

| Branch | Protection |
| ------ | ---------- |
| `develop` | Requires PR + at least 1 approval |
| `main` | Requires PR + 2 approvals |
| `release/*` | Requires PR + 2 approvals |

---

## Common mistakes

| Mistake | Fix |
| ------- | --- |
| Creating a branch from `main` | `git checkout -b Feature/123-desc develop` |
| Forgetting the issue number | `git branch -m Feature/desc Feature/123-desc` |
| Conflict with `develop` | Merge or rebase `develop` first |
| Push without upstream | `git push -u origin Feature/123-desc` |
