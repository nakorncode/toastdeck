---
work_item: 20261207-1254-notification-sounds
created: 2026-12-07T13:02:58+07:00
---

# Report: A set of free notification sounds ships with the app and plays when a card appears

## Result

The app now ships eight Android Open Source Project tones inside the executable and plays one when a new card appears, unless Play sound is off. The tone is picked under Settings, Sound tone, and choosing it plays a preview; the default is Argon. The review passed after README and licence-notice fixes. A random failure in a registry test was found and fixed on the way.

## Try it

1. Run `target\debug\toastdeck.exe`, open Settings, Sound tone, and click each tone to hear it.
2. Send yourself a toast and listen.
3. Turn Play sound off and send another; it stays silent.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| Library tests, with the WAV, setting, menu and chime tests | ran | evidence/tests.txt |
| A tone plays through the real audio API | ran | evidence/sound.txt |
| Clippy and format check | ran | evidence/lint.txt |
| `windows` is the only runtime dependency | ran | evidence/tree.txt |
| The settings end-to-end script passes and saves a tone | ran | evidence/e2e.txt |
| The README credits the sounds and their licence | read | Read the `Sounds` and `License` sections and followed the linked paths |

## Unsure choices

- D1: The app offers eight tones: Acrux, Adara, Altair, Alya, Antares, Argon, Capella and Vega, with Argon as the default
Low: another tone set means swapping files and the list in `sound::Tone`; a saved tone name that no longer exists falls back to the default.

## Undo

Revert the commits of this work item from the newest one back to the first; they are listed in the report and on the branch loom/20261207-1254-notification-sounds.

## Needs you

- You: listen to the tones and choose the final set and the default (decision D1 is proposed). The other 45 AOSP tones are in assets/sounds/aosp/.
- The installer row must ship the sound notice and the licence text with the program.
- No remote exists, so nothing was pushed.

## Lessons

- Embedding WAV bytes keeps one self-contained exe and needs no codec.
- Tests that share a registry parent key can collide; give each test its own key.
