---
name: pr-description
description: Use when asked for a pull request description in miteve-desktop to output copyable English markdown per project template at process level.
license: MIT
compatibility: opencode
---

# PR Description - markdown per template, process level only

This skill covers ONLY PR text generation. It does NOT change code, run builds, or decide branch names.

## Order

- Base: diff of the current branch vs `develop` (`git status`, `git diff`, `git log --oneline -10`). Never invent changes.
- Output: ONLY a copyable markdown block with:
  `# Pull Request`, `## User Story (As/I want/So that)`, `## Description`, `## Changes Made`, `## How to Test`, `## Acceptance Criteria`, `## Screenshots (if applicable)`.
- Process level, NOT technical: describe what the administrator can do now and how it flows (requesting content, reviewing suggestions, running the local pipeline, packaging). No method names, no SQL, no file lists unless needed to test.
- Target `develop` except for `develop->main` or `main->release/*` checkpoints. The title lives in `git-flow`; this skill only writes the body.
- `Docs/*` branches: body only accepts `docs:` changes.

## Format example

```md
# Pull Request
## User Story (As/I want/So that)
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
- [ ] `npm run build` and `cargo check` clean

## Screenshots (if applicable)
_Add evidence_
```

## Verification

- 7 sections, English, reflects the real diff against `develop`, no secrets.

## Out of scope

- Do NOT commit/push here. Markdown only.
- Do NOT include secrets, tokens, connection strings, or IPs.
- Do NOT define branch naming here. See `git-flow`.
