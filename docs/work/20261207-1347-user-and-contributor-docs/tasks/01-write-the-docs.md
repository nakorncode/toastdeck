---
id: 01
status: done
blocked_by: []
owns: [README.md, CONTRIBUTING.md]
verify: node .loom/validate.mjs check
test_first: false
---

# Write the user guide and the contributor guide

## Goal

A user can install and use toastdeck, and a contributor can build and check it, from these two pages.

## Acceptance

- [x] Both files cover what the spec lists.
- [x] Every relative link resolves.

## Notes

Written by the lead: text only.

## Evidence

```text
$ node .loom/validate.mjs check
loom: documents ok
exit 0
```
