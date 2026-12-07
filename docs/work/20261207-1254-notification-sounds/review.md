---
work_item: 20261207-1254-notification-sounds
created: 2026-12-07T13:02:36+07:00
base: db47eb244ce059d2bbe230abbdc095fb1744c8e0
verdict: pass
---

# Review: A set of free notification sounds ships with the app and plays when a card appears

## Checked

- Depth: deep, because two tasks change code. This run could not start sub-agents, so one reader covered both headings.
- Spec: each acceptance item and D1 to D7. The `PlaySoundW` call is sound: casting the byte pointer to `*const u16` without reading it as `u16` is not undefined behaviour, `SND_MEMORY` reads a byte image, and the embedded data is `'static`, so it outlives `SND_ASYNC` playback. The chime rule is checked before the event is applied; demo cards, status cards and the first listing stay silent. Cards of one burst that are drained in separate wake-ups restart the asynchronous sound, so one sound is still heard (by reading, not by ear). Each WAV has the frame count and sample rate of its OGG original. The unrelated registry test fix in `src/autostart.rs` was read and its tests pass.
- Standards: `AGENTS.md`, the dependency policy, `GLOSSARY.md` and the smell baseline; the WAV notice against the AOSP notice and the file list.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Library tests, with the WAV, setting, menu and chime tests | ran | evidence/tests.txt |
| A tone plays through the real audio API | ran | evidence/sound.txt |
| Clippy and format check | ran | evidence/lint.txt |
| `windows` is the only runtime dependency | ran | evidence/tree.txt |
| The settings end-to-end script passes and saves a tone | ran | evidence/e2e.txt |
| The README credits the sounds and their licence | read | Read the `Sounds` and `License` sections and followed the linked paths |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | Spec: the README `Status` section still said only the skeleton exists and listed free notification sounds as planned | minor | fixed in commit 5831379 |
| F2 | Spec (D3): the README `License` section named only the OGG folder, not the shipped WAV copies, and said the WAV notice holds the licence text, which it only points to | minor | fixed in commit 71e0c2c |
| F3 | Spec (D3): the WAV notice did not say that five stereo originals were mixed down to mono | minor | fixed in commit 3f0fa57 |
| F4 | Spec (D4): no test covered the sound setting gate of the chime, which was inline in the window handler | minor | fixed in commit edcdee1 |

## Accepted debt

none
