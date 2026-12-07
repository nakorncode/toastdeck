---
id: 03
status: done
blocked_by: []
owns: [README.md]
verify: none
test_first: false
---

# README tells what toastdeck is and how to build it

## Goal

A visitor learns what toastdeck is for, that it is early, how to build it and under which rules and license.

## Acceptance

- [x] `README.md` names the problem (Windows toasts show one at a time and vanish) and the idea (toasts stay on screen until dismissed)
- [x] It states the early status, the build steps (`cargo build --release --locked`) and the check commands of the CI
- [x] It states the dependency rule and the MIT license

## Notes

Text only, English, short. Link `docs/ROADMAP.md` for plans and `LICENSE` for the license. Do not promise features that do not exist yet; list them as planned.

## Evidence

No per-task run; the review's full check proves this task.

