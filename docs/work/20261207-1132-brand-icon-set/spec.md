---
id: 20261207-1132-brand-icon-set
status: active
created: 2026-12-07T11:32:00+07:00
kind: feature
---

# toastdeck.exe carries the toastdeck icon and Windows resources

## Problem

The project has a logo but the program has no icon, no version information and no Windows manifest, so Explorer, the taskbar and the tray would show a blank default. Later rows (tray, overlay) need an icon they can load from the executable.

Size: full spec, two tasks. Both are written for a weaker implementer.

## Decisions

| # | Decision | Why | Source |
|---|---|---|---|
| D1 | The icon set is PNG files at 16, 24, 32, 48, 64, 128 and 256 px, rendered with transparency from the chosen logo, plus one ICO that holds all seven as PNG entries | Windows Vista and later read PNG entries in ICO files; small sizes keep the tray crisp | assistant |
| D2 | The executable and tray icon use the dark-surface version of the logo (`variant-03-pinned-solid-dark.svg`) | Its front card is `#6366F1`, which has a contrast of 4.5 against white and 4.0 against `#111827`, so it reads on light and dark taskbars; the light-surface version fails on dark | proposed by assistant: judged from contrast numbers, never seen on a real taskbar; if wrong, the owner swaps one SVG and reruns the packer |
| D3 | The ICO is packed by a small dependency-free Node script, `scripts/make-ico.mjs`, from committed PNG files | Node is already needed for loom; no tool or crate to install | assistant |
| D4 | Resources are embedded by a build script with the `winresource` build dependency: icon as resource id 1, version information, and an application manifest | A build dependency is allowed by the dependency policy; it never ships in the executable | docs/decisions/20261207-1129-runtime-dependency-policy.md |
| D5 | The manifest asks for no elevation, per-monitor-v2 DPI awareness, long paths and Windows 10 compatibility | The app is a per-user tool and draws its own pixels, so it must handle DPI itself | assistant |

Withdrawn: embedding the resource with a hand-written `.rc` file (needs the Windows SDK tool and the same dependency in practice), generating PNGs inside the repository (needs a renderer that is not a project dependency).

## Acceptance

- [ ] `node --test scripts/make-ico.test.mjs` passes
- [ ] `assets/icons/toastdeck.ico` holds seven entries of 16, 24, 32, 48, 64, 128 and 256 px
- [ ] After `cargo build --locked`, `toastdeck.exe` reports product name `toastdeck`, a file version starting `0.1.0`, shows the logo as its icon and embeds a per-monitor-v2 manifest, proved by `scripts/check-exe-resources.ps1` exiting 0
- [ ] `cargo test --locked`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` still pass

## Out of scope

- Loading the icon in a tray or window (the tray row)
- Light and dark icon switching at run time
- A trademark or reverse image search of the logo

## Technical shape

A script reads PNG headers and writes the ICO directory and image data. A build script compiles the resources only when the target is Windows. A PowerShell check script builds the executable and inspects its version information, its extracted icon colour and its manifest text.

## Risks and unverified facts

- The icon is judged readable on light and dark taskbars from contrast numbers only (D2).
- `winresource` needs the Windows SDK resource compiler; it is present with the MSVC build tools this project already needs.

## Provenance

- docs/decisions/20261207-1129-runtime-dependency-policy.md
- logos/toastdeck/
