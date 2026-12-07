---
id: 02
status: done
blocked_by: [01]
owns: [.github/workflows/release.yml, README.md]
verify: node .loom/validate.mjs check
test_first: false
---

# A tag-driven release workflow, and the README that explains it

## Goal

A pushed version tag creates a draft release with the setup file, and the README says how to install,
remove and release toastdeck.

## Acceptance

- [x] The workflow triggers on `v*` tags only and asks for no more than `contents: write`.
- [x] A tag that differs from the crate version fails before anything is published.
- [x] The README covers install, update, remove, the SmartScreen warning and the release steps.

## Notes

Written by the lead: a short workflow with write access, and text.

## Evidence

```text
$ node .loom/validate.mjs check
loom: documents ok
exit 0
```
