---
id: 20261207-1326-native-banner-investigation
status: active
created: 2026-12-07T13:26:26+07:00
kind: chore
---

# Know whether toastdeck can hide the Windows toast banner, and say so

## Problem

Windows still shows its own banner next to every toastdeck card, so a new notification appears
twice for a few seconds. A user will ask for a switch that hides the Windows banner.

Nothing in the repository says whether such a switch can be built safely, so the question would be
investigated again each time it comes up.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | toastdeck offers no setting that hides the Windows banner, and writes no Windows notification setting | No documented way was found; the remaining route edits undocumented per-app registry values that stay changed if the app is removed or crashes | proposed: the owner may prefer to test the unsupported per-app registry route on their own machine |
| D2 | The findings go to a research record and the choice to a decision record | The question will come up again and the evidence should not be gathered twice | assistant |
| D3 | Nothing on the machine is changed to test a mechanism | Changing Windows notification settings reaches outside the repository | assistant |

Withdrawn: editing `ShowBanner` for every app; turning off all toasts with `ToastEnabled`; hiding the
banner window from outside; starting a focus session, which needs a token from Microsoft.

## Acceptance

- [x] A research record in `docs/research/` answers the question, with every finding marked
  `verified` or `unverified` and its source.
- [x] A decision record in `docs/decisions/` states that no banner setting is offered, and why.
- [x] `node .loom/validate.mjs check` passes.

## Out of scope

- Any code change, including a menu entry that opens the Windows notification settings.
- Testing registry values or Do Not Disturb on this machine.

## Technical shape

Documents only. No module changes.

## Risks and unverified facts

- Whether a per-app `ShowBanner` value of 0 hides a banner while the listener still receives the
  notification is untested; a test on a machine whose owner agrees would settle it.
- Whether the listener receives notifications held back by Do Not Disturb is untested; the same
  kind of test would settle it.

## Provenance

- Research record written by task 01.
