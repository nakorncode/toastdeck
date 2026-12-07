---
work_item: 20261207-1347-user-and-contributor-docs
created: 2026-12-07T13:50:15+07:00
---

# Report: A guide for users and a guide for contributors

## Result

The README is now a guide for users: install, first run, using the cards, settings, what is stored, troubleshooting and removal. The new CONTRIBUTING.md covers building, checks, the end-to-end scripts and their side effects, the code layout, rules and releasing.

## Try it

1. Read README.md as a new user would. 2. Follow the build and check commands in CONTRIBUTING.md.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| README covers the listed user topics | read | Sections compared with the list; content compared with the code |
| `CONTRIBUTING.md` covers the listed contributor topics | read | Sections compared with the list; content compared with the code and scripts |
| Every relative link points at a file in the repository | ran | evidence/links.txt |
| `node .loom/validate.mjs check` passes | ran | evidence/task-01.md |

## Unsure choices

None.

## Undo

Revert with `git revert` the commits of this work item on main, newest first; only documents change.

## Needs you

Check the wording about the notification access switch in Windows Settings, which was not checked on screen. Before the first version bump, scripts/check-exe-resources.ps1 needs its hardcoded 0.1.0 changed.

## Lessons

Review a guide against the code line by line; several sentences that read well were wrong. Say what the program does not do.
