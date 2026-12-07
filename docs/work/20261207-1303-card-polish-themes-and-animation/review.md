---
work_item: 20261207-1303-card-polish-themes-and-animation
created: 2026-12-07T13:23:23+07:00
base: 3b619acffaffd14fea046713e973b47a609d5366
verdict: pass
---

# Review: Refined cards: light and dark themes, a readable header, spacing and a subtle appear animation

## Checked

- Depth: deep, because more than one task changes code; one reviewer made both passes, as it could not start readers.
- Spec: the five acceptance items and D1 to D7, including every path that starts or stops the frame timer, brush recreation, theme change handling, the registry read and the longer capture polling round.
- Standards: AGENTS.md and the smell baseline; no `unwrap` or `expect` added outside tests; line endings of the changed files.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked --lib` passes with the named unit tests | ran | evidence/checks.txt |
| Clippy and fmt pass | ran | evidence/checks.txt |
| `windows` is the only runtime dependency | ran | evidence/checks.txt |
| The e2e script passes for light and dark, and the screenshots are described in the task notes | ran | evidence/checks.txt |
| With no new card, no frame timer is running | ran | evidence/checks.txt |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Standards: commit 06d24d3 turned `src/overlay/window.rs` and `src/overlay/layout.rs` from LF to CRLF, so every line showed as changed and history and merges suffered | minor | fixed in commit 7cb4ead |
| F2 | Spec: no pure test showed that the animation state goes idle after a card has appeared, which the last acceptance item asks for | minor | fixed in commit 3b656a6 |
| F3 | Standards: in `src/capture/listener.rs` the comment on `RECHECK_ROUND` still says "every half second" although the polling round is now 1.5 s, and the three added comment lines end in LF inside a CRLF file; no task owns the file | minor | proposal |
| F4 | Spec: a missing `AppsUseLightTheme` value gives the dark palette, as task 01 asks, although Windows apps are light when the value is absent (suspected, not tried on such a machine) | minor | proposal |
| F5 | Spec: if drawing keeps failing during an animation, or the frame timer cannot start, a new card stays faded until the next redraw (suspected, not reproduced) | minor | accepted debt |

## Accepted debt

- F5: both need a failing Windows drawing or timer call. A single failed last frame leaves a card that is already almost opaque, and retrying without a limit would break D6.
