---
id: 04
status: done
blocked_by: []
owns: [scripts/make-ico.test.mjs]
---

# Update the icon builder test for the new sizes

## Goal

The test of the committed icon file expects the nine images of spec decision D1.

## Acceptance

- [x] `node --test scripts/make-ico.test.mjs` passes.

## Notes

Found by the review: the test still listed seven sizes. Done: sizes and expected widths updated; the
test run passed.
