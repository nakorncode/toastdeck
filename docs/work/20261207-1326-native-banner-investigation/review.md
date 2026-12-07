---
work_item: 20261207-1326-native-banner-investigation
created: 2026-12-07T13:30:00+07:00
base: f1185d6ab7d9dac270333498e15a1c478aa84625
verdict: pass
---

# Review: Know whether toastdeck can hide the Windows toast banner, and say so

## Checked

- Depth: light; no task changes code or tests, and the diff holds documents only.
- Spec: the three acceptance items and D1 to D3. The cited web pages were fetched and compared with the findings they support. A search of the code found registry writes only to the Run key (`src/autostart.rs`) and only a read in `src/theme.rs`, so the app writes no Windows notification key.
- Standards: `AGENTS.md`, `GLOSSARY.md` and the smell baseline.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| A research record answers the question, with every finding marked and sourced | read | Read the record and compared the verified findings with their sources |
| A decision record states that no banner setting is offered, and why | read | Read the record against the research record and `src/` |
| `node .loom/validate.mjs check` passes | ran | task 01 |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Spec: the `NOC_GLOBAL_SETTING_TOASTS_ENABLED` finding cited a forum page that does not say it; only the question mentions the value, set to 1, as having no effect on Do Not Disturb | blocking | fixed in commit b202678 |
| F2 | Spec: the research answer called the remaining routes undocumented as a fact, which its own table marks unverified, and left out the focus session route | blocking | fixed in commit 4358708 |
| F3 | Spec: the decision record stated untested claims as fact (`ToastEnabled`, the banner window being tied to one Windows version, Microsoft documenting no way) | blocking | fixed in commit 2710158 |
| F4 | Spec: the decision record pointed users to the per-app banner switch, which the research record did not cover, without saying that its effect on cards is untested | minor | fixed in commit 9882def |
| F5 | Spec: two verified findings cited sources that did not show them fully (a how-to article for the listener member list, a script for a recorded pass) | minor | fixed in commit e665513 |
| F6 | Spec: decision D1 in `spec.md` says "No documented way exists", while the research supports only that none was found. Proposed wording: "No documented way was found". No task owns the spec | minor | proposal |

## Accepted debt

none
