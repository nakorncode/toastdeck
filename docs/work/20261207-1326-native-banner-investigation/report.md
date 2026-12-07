---
work_item: 20261207-1326-native-banner-investigation
created: 2026-12-07T13:29:58+07:00
---

# Report: Know whether toastdeck can hide the Windows toast banner, and say so

## Result

No documented way was found to hide the banners of other apps while still receiving them, so toastdeck offers no such setting and writes no Windows notification setting. The evidence is in docs/research/20261207-1328-hiding-the-windows-toast-banner.md and the choice in docs/decisions/20261207-1327-no-setting-to-hide-the-windows-banner.md.

## Try it

1. Read the research and decision records. 2. Optionally turn off the banners of one app in Windows Settings and check whether toastdeck still shows its card.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| A research record answers the question, with every finding marked and sourced | read | Read the record and compared the verified findings with their sources |
| A decision record states that no banner setting is offered, and why | read | Read the record against the research record and `src/` |
| `node .loom/validate.mjs check` passes | ran | evidence/task-01.md |

## Unsure choices

- D1: toastdeck offers no setting that hides the Windows banner, and writes no Windows notification setting
Low: no code depends on the choice; adding the setting later is a new work item.

## Undo

Revert with `git revert` the commits of this work item on main, newest first; only documents change.

## Needs you

Decide whether to keep decision D1 (proposed). Testing the per-app registry route or Do Not Disturb needs your agreement because it changes Windows settings.

## Lessons

Say that no documentation was found, not that none exists. A source marked verified must itself support the whole sentence.
