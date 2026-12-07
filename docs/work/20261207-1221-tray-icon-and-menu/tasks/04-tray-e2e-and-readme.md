---
id: 04
status: done
blocked_by: [03]
owns: [scripts/e2e-tray.ps1, README.md]
verify: none
test_first: false
---

# The tray end-to-end script and the README

## Goal

`scripts/e2e-tray.ps1` proves on a real desktop that the tray icon appears, a second copy exits, Quit ends the process and the icon goes away; the README explains the tray.

## Acceptance

- [x] `powershell -NoProfile -File scripts/e2e-tray.ps1` prints `PASS` (exit 0) or `FAIL <reason>` (exit 1); its output is copied into the task notes
- [x] The README's command-line section no longer says the app has no tray, and has a short `## Tray` section naming the three menu entries

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo. Read `scripts/e2e-overlay.ps1` (style, DPI call, P/Invoke type, build step, exe path) and `src/tray/window.rs` (`TRAY_CLASS`, `ICON_ID`, command ids in `src/tray/menu.rs`: `ID_RETRY` 1001, `ID_CLEAR_ALL` 1002, `ID_QUIT` 1003).

`scripts/e2e-tray.ps1` (Windows PowerShell 5 compatible, ASCII only), steps: (1) refuse with `FAIL` when a window of class `ToastdeckTray` already exists (a toastdeck is running; do not stop it); (2) build with `cargo build --locked` as the overlay script does; (3) start `toastdeck.exe` with no arguments; (4) wait up to 5 s for a message-only window of class `ToastdeckTray` (`FindWindowExW` with parent `HWND_MESSAGE` = -3); (5) call `Shell_NotifyIconGetRect` with `NOTIFYICONIDENTIFIER { cbSize, hWnd, uID = 1 }` and require success and a non-empty rectangle; print the rectangle; (6) start a second `toastdeck.exe`, require that it exits within 5 s with code 0 and that the first is still running; (7) `SendMessageW(hwnd, WM_COMMAND = 0x0111, 1002, 0)` (Clear all) and require the process to still run; (8) `SendMessageW(hwnd, WM_COMMAND, 1003, 0)` (Quit) and require the first process to exit within 5 s; (9) require that the tray window is gone and that `Shell_NotifyIconGetRect` for the old handle now fails. Always stop any process the script started (only those it started), even on error. Print `PASS tray icon at <rect>` or `FAIL <reason>`. Run it once and put the output under `## Notes` in this task file.

`README.md`: remove the sentence that says the app has no tray; add a `## Tray` section: the icon, a click opens the menu, `Retry notification access`, `Clear all`, `Quit`, one copy runs at a time.

Run 1 of `powershell -NoProfile -File scripts/e2e-tray.ps1` (exit 0), from the worktree, with `CARGO_TARGET_DIR` set to `G:\NakornCode\git\toastdeck\target`:

```
step 1: refuse when a tray window already exists
step 2: build with cargo build --locked
step 3: start toastdeck.exe with no arguments
step 4: wait up to 5 s for the tray window
step 5: read the icon rectangle
icon rectangle 2278,1380-2318,1440
step 6: start a second copy; it must exit with code 0 while the first runs
step 7: Clear all; the app must keep running
step 8: Quit; the app must exit within 5 s
step 9: the tray window and the icon must be gone
PASS tray icon at 2278,1380-2318,1440
```

Afterwards `Get-Process toastdeck` finds no process.

## Evidence

No per-task run; the review's full check proves this task.

