---
id: 20261207-1330-installer-and-release-workflow
status: active
created: 2026-12-07T13:30:44+07:00
kind: feature
---

# Install toastdeck with one click, and release it from a version tag

## Problem

To use toastdeck today a person has to install Rust and build it. There is no setup file, no entry in
the list of installed apps and no clean way to remove it.

The maintainer has no repeatable way to produce a release.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The installer is built with NSIS | One free tool that makes a single setup file; version 3.13 is on the maintainer's machine | assistant |
| D2 | Per user, no administrator rights, installed to `%LOCALAPPDATA%\Programs\toastdeck` | toastdeck needs nothing machine-wide | assistant |
| D3 | One click: no question pages; the progress window closes by itself and toastdeck starts, except in a silent install | The owner asked for one click | the roadmap row |
| D4 | The installer ships `toastdeck.exe`, `LICENSE`, and the sound notices and Apache licence text in their repository folder layout | The licence of the sounds requires the notice in binary distributions, and the notice refers to its neighbours by relative path | `assets/sounds/wav/NOTICE.md` |
| D5 | Install and uninstall first ask a running toastdeck to close by sending `WM_CLOSE` to its overlay window | A running program file cannot be replaced, and a clean close removes the tray icon | assistant |
| D6 | Uninstall removes the program, the Start menu shortcut, the installed-apps entry and the `toastdeck` start-with-Windows value when it starts this installation, and keeps `%APPDATA%\toastdeck` | A leftover start entry points at nothing; settings are the user's data | assistant |
| D7 | The installer does not turn start with Windows on | The app's own setting is off by default | assistant |
| D8 | A pushed tag `vX.Y.Z` that matches the version in `Cargo.toml` builds the installer, writes its SHA-256 and creates a draft GitHub release; a person publishes it | A published release cannot be fully taken back, and checks before the first release are still open | proposed: the roadmap says the workflow publishes; a draft adds one click for safety |
| D9 | A test variant of the installer, built with `TEST_INSTALL`, writes only into its target folder, and a script installs and removes it there | Proves the file list and the uninstaller without changing the machine | assistant |
| D10 | No code signing | A certificate costs money | assistant |
| D11 | The C runtime is linked statically into the program | The setup file ships no Visual C++ runtime, and a clean Windows has none | review finding F3, assistant |

Withdrawn: Inno Setup (not on the maintainer's machine); MSI through WiX (more moving parts);
installing for all users.

## Acceptance

- [x] `powershell -ExecutionPolicy Bypass -File scripts/build-installer.ps1` writes
  `toastdeck-setup-<version>.exe` and makensis reports no warning.
- [x] `powershell -ExecutionPolicy Bypass -File scripts/e2e-installer.ps1` installs the test variant
  into a temporary folder, finds every shipped file, uninstalls it, finds the folder gone, and
  confirms that the installed-apps entry and the Start menu shortcut did not change.
- [x] `.github/workflows/release.yml` runs only for tags that start with `v`, has write access to
  contents only, refuses a tag that differs from the crate version and creates a draft release.
- [x] The README says how to install, update and remove toastdeck and how a release is made.

## Out of scope

- Running the real installer on this machine; publishing or pushing anything.
- Code signing, automatic updates, package managers.

## Technical shape

An NSIS script under `installer/`, a PowerShell script that builds the program and calls makensis,
a PowerShell check for the test variant, and one GitHub workflow.

## Risks and unverified facts

- The release workflow has never run; the first pushed tag settles it.
- The real installer has never been run; installing it on a machine settles it.
- Windows SmartScreen will warn about the unsigned setup file.

## Provenance

- `assets/sounds/wav/NOTICE.md`.
