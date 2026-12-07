---
id: 20261207-1347-user-and-contributor-docs
status: active
created: 2026-12-07T13:47:37+07:00
kind: chore
---

# A guide for users and a guide for contributors

## Problem

The README mixes what a user needs with build and release steps, and leaves out what surprises a new
user: granting notification access, that dismissing a card does not clear the Windows notification
list, and what to do when no card appears.

A contributor has no page that says how the code is laid out, which checks to run and which of them
touch the desktop.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | `README.md` is for users; `CONTRIBUTING.md` is for contributors, and the README links to it | Each reader finds their part, and GitHub surfaces both names | assistant |
| D2 | English only | The project's documents are English | the owner's global instructions |
| D3 | Statements describe what the code does today, including limits | A guide that promises more than the program does costs trust | assistant |
| D4 | No screenshots | A screenshot of a real desktop can show private content | assistant |

Withdrawn: a documentation site; a separate user manual under `docs/`, where loom checks the layout.

## Acceptance

- [x] The README covers install, first run and notification access, using the cards, the tray menu and
  settings, what is logged and kept, troubleshooting, removal and the licences.
- [x] `CONTRIBUTING.md` covers requirements, build and checks, the end-to-end scripts and their side
  effects, the source layout, the dependency rule, the documents under `docs/` and releasing.
- [x] Every relative link in both files points at a file in the repository.
- [x] `node .loom/validate.mjs check` passes.

## Out of scope

- Any code change.

## Technical shape

Two Markdown files.

## Risks and unverified facts

- The path to the notification access switch in Windows Settings was not checked on screen.
- Windows 10 is untested; the program was built and run on Windows 11 build 26300 only.

## Provenance

- The source under `src/` and the script headers under `scripts/`.
