---
id: 04
status: open
blocked_by: [03]
owns: [src/app.rs, scripts/e2e-overlay.ps1, README.md]
verify: cargo test --locked --lib app::
test_first: false
---

# The theme in the app, and screenshots of both themes

## Goal

The app gives the overlay the palette of the chosen theme, follows a Windows theme change, and the overlay script can take a screenshot of the light and the dark look.

## Acceptance

- [ ] `cargo test --locked --lib app::`, `cargo test --locked`, clippy and fmt pass
- [ ] `scripts/e2e-overlay.ps1 -Theme light` and `-Theme dark` print `PASS` and a screenshot path; the output is copied into the task notes
- [ ] The README mentions the themes

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Write scratch output outside the repo. Read `src/app.rs`, `src/theme.rs`, `src/overlay/window.rs`, `scripts/e2e-overlay.ps1`. Never write the real `Run` key or `%APPDATA%`; every run sets `TOASTDECK_SETTINGS_DIR` to a temporary folder.

`src/app.rs`: after loading the settings and creating the overlay, `overlay.set_palette(theme::resolve(settings.theme, theme::system_is_light()))`; do the same on `Change::Theme` and on `UiMessage::DisplayChanged` (Windows sends `WM_SETTINGCHANGE` when the app theme changes), then render.

`scripts/e2e-overlay.ps1`: add `-Theme` (`system` by default, `light`, `dark`); the script already uses a temporary settings folder, so write `settings.txt` there with `theme=<value>` before starting the app; the screenshot name includes the theme when it is not `system` (`toastdeck-overlay-<corner>-<theme>.png`); give the animation 1 s before the screenshot.

`README.md`: one sentence in `## Settings` about the Theme submenu (System, Light, Dark).

## Evidence

