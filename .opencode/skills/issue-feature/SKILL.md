---
name: issue-feature
description: Use when asked to generate a GitHub issue for a new feature in miteve-desktop to output copyable English markdown with only the project fields.
license: MIT
compatibility: opencode
---

# Issue Feature — copyable markdown, process level

This skill covers ONLY issue text generation for features. It does NOT change code, create branches, or file the issue. The templates under `.github/ISSUE_TEMPLATE/` are the reference; this skill outputs the equivalent copyable markdown.

## Order

- Title format: `<emoji> <short English title>` (e.g. `🖥️ Create Miteve Desktop app`). The entire issue is written in English.
- Input: title only. Infer reasonable content + repo context; never invent out-of-scope work.
- Output: ONLY a copyable markdown block, no intro/outro, with EXACTLY these fields in order:
  `## User Story`, `## Description`, `## Acceptance Criteria`, `## Objective`, `## Reported By`, `## Mockups`.
- `User Story`: format `**As** [role]`, `**I want** [feature]`, `**So that** [benefit]`.
- `Acceptance Criteria`: checklist `- [ ] ...` derived from the title.
- `Objective`: checkboxes `Request content, Suggestions, Local pipeline, Admin/UI, API, Packaging, General`; tick only what is involved.
- `Mockups`: `_N/A_` if none. Everything in English, process level, no code/SQL/files/secrets.

## Format example

```md
## User Story
**As** an administrator
**I want** to see the local pipeline status next to each suggestion
**So that** I know which requests are still pending without leaving the app

## Description
Show the status of each local pipeline request next to the API suggestion in the "Solicitar contenido" tab.

## Acceptance Criteria
- [ ] Status visible for each requested suggestion
- [ ] Updates when local retrieval finishes or fails
- [ ] Legible with a narrow window

## Objective
- [x] Request content
- [x] Suggestions
- [x] Local pipeline
- [ ] Admin/UI
- [ ] API
- [ ] Packaging
- [ ] General

## Reported By
_To be defined_

## Mockups
_N/A_
```

## Verification

- 6 exact sections, As/I want/So that story, English.

## Out of scope

- Do NOT commit/push or call the GitHub API. Markdown only.
- Do NOT define the end-to-end flow here. See `issue-flow`.
- Do NOT define branch/commit naming here. See `git-flow`.
