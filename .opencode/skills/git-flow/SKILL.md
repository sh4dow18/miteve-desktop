---
name: git-flow
description: Use when creating branches, commits, or PRs in miteve-desktop for branch naming, conventional commits with scope, and PR targets.
license: MIT
compatibility: opencode
---

# Git Flow - git conventions only

This skill covers ONLY branch/commit/PR naming. It does NOT cover version bumping or code style.

## Order

1. Branch from an up-to-date `develop`: `Type/<issue>-short-description`, types `Feature|Fix|Refactor|Docs` capitalized. Description in English, lowercase, hyphen-separated (e.g. `Feature/123-pipeline-download-queue`). Exempt: `main`, `develop`, `release/*`, `hotfix/*`.
2. Conventional commit + issue: `#<issue> <type>(<scope>): <desc>` in lowercase English. Types `feat|fix|refactor|docs|style|test|chore`. **Scope is mandatory** (tightens vague `feat/fix`): e.g. `#123 feat(pipeline): add local fetch queue`, `#45 fix(suggestions): handle empty api response`. Branch `#` == commit `#`. `Docs/*` branches only accept `docs:`.
3. PR: title exactly = branch name; target `develop`; body per `pr-description`. This repo has no local hooks: `branch-lint.yml` and `commitlint.yml` validate in CI. Never push directly to `develop`/`main`.
4. Merges: `develop` 1 approval, `main`/`release/*` 2 approvals. Squash and merge, delete the branch, sync local `develop`.
5. Never commit `node_modules/`, `dist/`, `src-tauri/target/`, `src-tauri/gen/schemas/`, real `.env*` files, or generated installers (`*.msi`, `*.exe`, `*.deb`, `*.AppImage`).

## Naming

- Scope = project area: `requests|suggestions|pipeline|admin|ui|api|release|qa`. E.g. `#78 feat(requests): add status filter`, `#90 fix(admin): avoid duplicate suggestion fetch`.

## Verification

- `git log --oneline -5` shows `#<issue> type(scope): desc`; `git status` is clean of artifacts; branch/commit CI is green.

## Out of scope

- Do NOT bump versions here. See `version-tag`.
- Do NOT define QA here. See `issue-flow`.
- Do NOT define the PR body here. See `pr-description`.
