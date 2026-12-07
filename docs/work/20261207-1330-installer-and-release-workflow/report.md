---
work_item: 20261207-1330-installer-and-release-workflow
created: 2026-12-07T13:40:00+07:00
---

# Report: Install toastdeck with one click, and release it from a version tag

## Result

A one-click setup file installs toastdeck for the current user, starts it and can remove it again. A pushed version tag builds that file and creates a draft release. The program no longer needs the Visual C++ runtime, which a clean Windows does not have.

## Try it

1. Run `powershell -ExecutionPolicy Bypass -File scripts/build-installer.ps1`. 2. Run the setup file from `target/installer/`, look at the Start menu and the installed apps list, then remove it there.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| The build script writes the setup file and makensis reports no warning | ran | evidence/review-installer.txt |
| The check installs and removes the test variant and the machine entries do not change | ran | evidence/review-installer.txt |
| The release workflow runs for `v*` tags, writes contents only, refuses a differing tag and creates a draft | read | `.github/workflows/release.yml`; the tag reaches the script only through an environment variable; the workflow has never run |
| The README says how to install, update, remove and release | read | `README.md` |

## Unsure choices

- D8: A pushed tag `vX.Y.Z` that matches the version in `Cargo.toml` builds the installer, writes its SHA-256 and creates a draft GitHub release; a person publishes it
Low: removing one flag in the workflow publishes releases directly.

## Undo

Revert with `git revert` the commits of this work item on main, newest first. A machine that ran the setup file is cleaned by uninstalling toastdeck.

## Needs you

Run the real setup file once, best on a clean PC: it has never been run. Push a version tag to try the release workflow, which has never run; decision D8 (draft release) is proposed. Do the image and trademark search before publishing. The task 03 fix was made after the review and is covered by its failing-then-passing check only.

## Lessons

A program that runs on the build machine can still fail on a clean one; check its imports. A silent installer must be tested with the program file in use.
