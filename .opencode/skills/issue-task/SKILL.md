---
name: issue-task
description: Use when asked to generate a GitHub issue for a general task in miteve-desktop to output copyable English markdown with only the project fields.
license: MIT
compatibility: opencode
---

# Issue Task — copyable markdown, process level

This skill covers ONLY issue text generation for tasks. It does NOT change code, create branches, or file the issue. The templates under `.github/ISSUE_TEMPLATE/` are the reference; this skill outputs the equivalent copyable markdown.

## Order

- Title format: `<emoji> <short English title>` (e.g. `📝 Document upload flow`). The entire issue is written in English.
- Input: title only. Infer reasonable content + repo context; never invent out-of-scope work.
- Output: ONLY a copyable markdown block, no intro/outro, with EXACTLY these fields in order:
  `## Description`, `## Tasks`, `## Objective`, `## Reported By`.
- `Description`: ONE single paragraph, no line breaks or lists.
- `Tasks`: checklist `- [ ] ...` derived from the title.
- `Objective`: checkboxes `Request content, Suggestions, Local pipeline, Admin/UI, API, Packaging, General`; tick only what is involved.
- Everything in English, process level, no code/SQL/files/secrets.

## Format example

```md
## Description
Separate the local content retrieval logic into Rust services independent from the commands exposed to the window.

## Tasks
- [ ] Identify which part of local retrieval depends on the window
- [ ] Move that logic into services callable from the commands
- [ ] Verify the "Solicitar contenido" tab still behaves the same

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
```

## Verification

- 4 exact sections, single-paragraph description, English.

## Out of scope

- Do NOT commit/push or call the GitHub API. Markdown only.
- Do NOT define the end-to-end flow here. See `issue-flow`.
- Do NOT define branch/commit naming here. See `git-flow`.
