# Development Team

> Collaborators, roles and responsibilities in MiTeVe-Desktop.

---

## Team structure

**MiTeVe Team** owns `miteve-desktop` and is responsible for its development, QA and
publication via GitHub Releases.

| Team | Role |
| ---- | ---- |
| **MiTeVe Team** | Repo owner. Development, QA and releases |
| **QA** | Tests builds/installers on `develop` and release candidates before `main` |
| **User** | Reports bugs and suggests content (issues with `Bug` / `Request`) |

---

## Active collaborators

| GitHub user | Role |
| ----------- | ---- |
| `@sh4dow18` | Repository administrator, full-stack development (React/TS + Rust/Tauri) |

> `auto-assign.yml` requests reviewers for everyone in `team = ['sh4dow18']` except the
> author, sets the author as assignee (collaborators only), and copies labels from the
> issue linked by the branch.

---

## Areas of responsibility

Everyone works across all layers (`features -> shared`, `commands -> services`).

### Exception: database schema changes

Any schema change (tables, columns, constraints) **does not happen in this repo**. It lives
in `miteve-api`. `miteve-desktop` has no local database.

In `miteve-desktop` only these areas are touched:

- Tauri IPC contracts (`src-tauri/src/commands/*` <-> `src/shared/api/*`, `src/shared/ipc/*`)
- Local retrieval pipeline (`src-tauri/src/services/*`: scrape, download, unrar, ffmpeg, DASH, verify, upload)
- Core config and credentials (`src-tauri/src/services/config.rs`, keychain/stronghold)

---

## Work methodology

**Kanban** is used in GitHub Projects (project **Miteve Desktop**, #11, copied from
"Miteve APK" with `Priority`, `Size`, `Estimate`, `Start date` and `Target date` fields).
No SCRUM.

1. Tasks are created by MiTeVe Team, QA or users (issues).
2. Work is pulled by priority.
3. No dailies or ceremonies.

---

## Communication channels

| Channel | Use |
| ------- | --- |
| GitHub Issues | Bugs, features, tasks (templates in `.github/ISSUE_TEMPLATE/`) |
| GitHub Pull Requests | Code review and approval |
| GitHub Projects | Kanban tracking |

---

## Onboarding process

For new members:

1. **Access**: request access from `sh4dow18`.
2. **Tools**: install [Requirements](01-requirements.md).
3. **Clone and run**: follow [Getting Started](02-getting-started.md).
4. **Learn the flow**: read [Workflow](04-workflow.md) and [Branching Strategy](05-branching.md).
5. **Style**: get familiar with [Code Style](08-code-style.md) and skills `git-flow`, `tauri-ipc`, `srp-audit`.
6. **First task**: start with a small task assigned by MiTeVe Team.
