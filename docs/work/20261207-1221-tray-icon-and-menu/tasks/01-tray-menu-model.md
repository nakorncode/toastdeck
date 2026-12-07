---
id: 01
status: open
blocked_by: []
owns: [src/tray/mod.rs, src/tray/menu.rs, src/lib.rs]
verify: cargo test --locked --lib tray::menu::
test_first: true
---

# The pure model of the tray menu

## Goal

`tray::menu` decides which menu items exist, which are enabled, what each command is, and what the tooltip says, with no Windows API.

## Acceptance

- [ ] `cargo test --locked --lib tray::menu::` passes with every test named below
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. `src/lib.rs` gains `pub mod tray;`; `src/tray/mod.rs` holds only `pub mod menu;` for now (task 02 adds `pub mod window;`). No Windows API, no new dependency.

`src/tray/menu.rs` public items:

- `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum TrayCommand { RetryAccess, ClearAll, Quit }`.
- `pub const ID_RETRY: u32 = 1001; pub const ID_CLEAR_ALL: u32 = 1002; pub const ID_QUIT: u32 = 1003;` and `pub fn command_for_id(id: u32) -> Option<TrayCommand>` (`None` for any other id) and `pub fn id_for_command(command: TrayCommand) -> u32`.
- `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct MenuState { pub access: CaptureAccess, pub cards: usize }` (use `crate::model::CaptureAccess`).
- `#[derive(Clone, Debug, PartialEq, Eq)] pub enum MenuItem { Command { id: u32, label: &'static str, enabled: bool }, Separator }`.
- `pub fn menu_items(state: MenuState) -> Vec<MenuItem>`: in order `Retry notification access` (id `ID_RETRY`; enabled unless `access == CaptureAccess::Allowed`), `Clear all` (id `ID_CLEAR_ALL`; enabled when `cards > 0`), `Separator`, `Quit` (id `ID_QUIT`; always enabled).
- `pub const TOOLTIP_LIMIT: usize = 127;` and `pub fn tooltip(cards: usize) -> String`: `toastdeck` for 0, `toastdeck - 1 notification` for 1, `toastdeck - N notifications` otherwise; never longer than `TOOLTIP_LIMIT` UTF-16 units.

Tests (pure): `retry_is_enabled_unless_access_is_allowed`, `clear_all_is_enabled_only_with_cards`, `quit_is_always_enabled`, `separator_comes_before_quit`, `ids_round_trip_through_commands`, `unknown_id_is_not_a_command`, `tooltip_for_zero_one_and_many`, `tooltip_fits_the_limit`.

## Evidence

