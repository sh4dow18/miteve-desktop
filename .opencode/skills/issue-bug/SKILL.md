---
name: issue-bug
description: Use when asked to generate a GitHub issue for a bug in miteve-desktop to output copyable English markdown with only the project fields.
license: MIT
compatibility: opencode
---

# Issue Bug — copyable markdown, process level

This skill covers ONLY issue text generation for bugs. It does NOT change code, create branches, or file the issue. The templates under `.github/ISSUE_TEMPLATE/` are the reference; this skill outputs the equivalent copyable markdown.

## Order

- Title format: `<emoji> <short English title>` (e.g. `🐛 Upload fails with 401`). The entire issue is written in English.
- Input: title only. Infer reasonable content + repo context; never invent out-of-scope work.
- Output: ONLY a copyable markdown block, no intro/outro, with EXACTLY these fields in order:
  `## Description`, `## Steps to Reproduce`, `## Expected Behavior`, `## Actual Behavior`, `## Objective`, `## Reported By`, `## Screenshots`.
- `Steps to Reproduce`: numbered list starting `1. Open the app and go to '...'`.
- `Objective`: checkboxes `Request content, Suggestions, Local pipeline, Admin/UI, API, Packaging, General`; tick only what is involved, default `General` when unsure.
- `Reported By`: leave unticked unless stated.
- `Screenshots`: `_Add evidence_` if none.
- Everything in English, process level (what the administrator sees in the app), no method names, no SQL, no file lists, no secrets/tokens/IPs.

## Format example

```md
## Description
The local pipeline leaves a request stuck in "in progress" forever when the API returns no suggestions.

## Steps to Reproduce
1. Open the app and go to the admin panel
2. Open the 'Solicitar contenido' tab
3. Submit a request while the API returns no suggestions

## Expected Behavior
- [ ] The request ends with a clear status (error or no results)

## Actual Behavior
The request stays "in progress" and cannot be retried.

## Objective
- [ ] Request content
- [ ] Suggestions
- [x] Local pipeline
- [ ] Admin/UI
- [ ] API
- [ ] Packaging
- [ ] General

## Reported By
_To be defined_

## Screenshots
_Add evidence_
```

## Verification

- 7 exact sections, English, no code/secrets.

## Out of scope

- Do NOT commit/push or call the GitHub API. Markdown only.
- Do NOT define the end-to-end flow here. See `issue-flow`.
- Do NOT define branch/commit naming here. See `git-flow`.
