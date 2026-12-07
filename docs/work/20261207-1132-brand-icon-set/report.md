---
work_item: 20261207-1132-brand-icon-set
created: 2026-12-07T11:37:31+07:00
---

# Report: toastdeck.exe carries the toastdeck icon and Windows resources

## Result

toastdeck.exe now carries the toastdeck logo as its icon, a product name and version, and a manifest that makes it per-monitor DPI aware. The icon set (seven PNG sizes and one ICO) is in the repository with a small script that rebuilds the ICO. Nothing visible runs yet, so the icon has not been seen on a real taskbar.

## Try it

1. Run ``cargo build --locked`` and open ``target\debug`` in Explorer: ``toastdeck.exe`` shows the pinned-deck logo.
2. Run `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check-exe-resources.ps1` and see seven `ok` lines.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `node --test scripts/make-ico.test.mjs` passes | ran | evidence/task-01.md |
| `assets/icons/toastdeck.ico` holds seven entries of 16 to 256 px | ran | evidence/task-01.md |
| `toastdeck.exe` reports name, version, icon and per-monitor-v2 manifest | ran | evidence/task-02.md |
| `cargo test`, clippy and fmt still pass | read | full check run in this review passed: fmt, clippy, test, release build, make-ico test, exe resources check, loom check |

## Unsure choices

- D2: The executable and tray icon use the dark-surface version of the logo (`variant-03-pinned-solid-dark.svg`)
Low: if the dark-surface logo reads badly on a light taskbar, swap one SVG in the icon source and run the packer again.

## Undo

Revert the commits of this work item, newest first: ``feat: embed icon, version and manifest in the executable``, ``feat: add icon set and ICO packer`` and ``docs: add work item 20261207-1132-brand-icon-set``.

## Needs you

- Look at the icon on a light and a dark taskbar once the tray exists; decision D2 (dark-surface logo) is a proposed choice, see ``questions.md``.

## Lessons

None.
