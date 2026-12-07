---
id: 01
status: done
blocked_by: []
owns: [docs/research, docs/decisions]
verify: node .loom/validate.mjs check
test_first: false
---

# Record the findings and the banner decision

## Goal

The repository answers whether the Windows banner can be hidden safely, and says what was chosen.

## Acceptance

- [x] The research record answers the question and marks every finding.
- [x] The decision record states the choice, the rejected routes and what later work must respect.

## Notes

Written by the lead: the owned paths are text only.

## Evidence

```text
$ node .loom/validate.mjs check
loom: documents ok
exit 0
```
