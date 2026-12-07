---
work_item: 20261207-1221-tray-icon-and-menu
created: 2026-12-07T12:34:00+07:00
base: eccee167c1b6995bddcef2acd75afeb68c302034
verdict: pass
---

# Review: A tray icon with a menu to retry capture, clear all cards and quit

## Checked

- Depth: deep, because three tasks change code; one reviewer made both passes.
- Spec: every acceptance item and decision D1 to D10 checked against the code; `scripts/e2e-tray.ps1` and `scripts/e2e-overlay.ps1 -All` were run. The popup menu itself cannot be driven from a script and was checked by reading.
- Standards: AGENTS.md rules and the smell baseline; no unwrap or expect in non-test code, every unsafe block has a SAFETY note, the only runtime dependency is `windows`.

## Proof

| Acceptance | Proof | Evidence |
|---|---|---|
| `cargo test --locked --lib` passes with the unit tests named | ran | task 03 |
| clippy with `-D warnings` and `cargo fmt --check` pass | ran | task 03 |
| `cargo tree` lists `windows` as the only runtime dependency | ran | evidence/cargo-tree.txt |
| `scripts/e2e-tray.ps1` prints PASS | ran | evidence/e2e-tray.txt |
| After the process ends the icon is gone | ran | evidence/e2e-tray.txt |

## Findings

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F1 | `src/tray/window.rs` `show_menu`: with version 4 callbacks a right click may send both `WM_RBUTTONUP` and `WM_CONTEXTMENU`; the second would call `show_menu` again from inside the first menu's message loop. Suspected; fixed with a `MENU_OPEN` guard. | minor | fixed in commit 90b157d |
| F2 | Resource handling confirmed sound: the menu is destroyed on every path after creation, the icon is shared (`LR_SHARED`) and never destroyed, `NIM_DELETE` runs in `Tray::drop`, which the Quit path reaches through `app.tray = None`; the mutex handle is closed in `Guard::drop`. No action. | minor | accepted debt |
| F3 | `set_state` loads the icon handle although it only changes the tooltip (`icon_data` always calls `load_icon`); harmless with a shared icon. | minor | proposal |
| F4 | The `Wake` path calls `read_or_request_access` while the app is borrowed and may block the UI thread on a prompt; this is the existing design of the threading decision, and a tray command arriving meanwhile is dropped by `try_borrow_mut`, not a panic. | minor | accepted debt |

## Accepted debt

- F2: nothing to fix; recorded so the checked resource paths are visible.
- F4: inherited from docs/decisions/20261207-1139-app-threading-model.md.
