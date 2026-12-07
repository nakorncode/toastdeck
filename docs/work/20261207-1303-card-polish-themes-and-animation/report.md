---
work_item: 20261207-1303-card-polish-themes-and-animation
created: 2026-12-07T13:26:04+07:00
---

# Report: Refined cards: light and dark themes, a readable header, spacing and a subtle appear animation

## Result

Cards now have rounded corners, a soft shadow, an indigo accent bar and a readable header, in a dark and a light theme that follows Windows or the Theme menu. A new card fades and slides in, and appears at once when Windows animation effects are off. Idle processor use fell by more than half because notifications are now polled every 1.5 seconds.

## Try it

1. Run `cargo run --release -- --demo` and look at the cards. 2. Open the tray menu, choose Settings, Theme, and switch between Light and Dark.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked --lib` passes with the named unit tests | ran | evidence/checks.txt |
| Clippy and fmt pass | ran | evidence/checks.txt |
| `windows` is the only runtime dependency | ran | evidence/checks.txt |
| The e2e script passes for light and dark, and the screenshots are described in the task notes | ran | evidence/checks.txt |
| With no new card, no frame timer is running | ran | evidence/checks.txt |

## Unsure choices

- D3: The look: a rounded card (radius 12) with a thin border and a soft drop shadow, a 3 DIP accent bar in the brand indigo on the left edge, a header drawn on its own rounded backdrop, and a little more air between lines
Low: the look lives in one palette module and one drawing function, and nothing else depends on it.

## Undo

Revert with `git revert` the commits from 811d99e to 506ed65, newest first.

## Needs you

Judge the card look (decision D3 is proposed) and watch the fade-in on a real screen. Nothing was pushed: no remote exists.

## Lessons

Measure idle processor use before blaming drawing; the cost was the polling loop. A script that closes windows by class name must first check that no real instance is running.
