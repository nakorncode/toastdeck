---
id: 01
status: done
blocked_by: []
owns: [src/tray/mod.rs, src/tray/menu.rs, src/lib.rs]
verify: cargo test --locked --lib tray::menu::
test_first: true
---

# The pure model of the tray menu

## Goal

`tray::menu` decides which menu items exist, which are enabled, what each command is, and what the tooltip says, with no Windows API.

## Acceptance

- [x] `cargo test --locked --lib tray::menu::` passes with every test named below
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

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

```text
$ cargo test --locked --lib tray::menu::

running 8 tests
test tray::menu::tests::clear_all_is_enabled_only_with_cards ... FAILED
test tray::menu::tests::tooltip_for_zero_one_and_many ... FAILED
test tray::menu::tests::separator_comes_before_quit ... FAILED
test tray::menu::tests::ids_round_trip_through_commands ... FAILED
test tray::menu::tests::retry_is_enabled_unless_access_is_allowed ... FAILED
test tray::menu::tests::tooltip_fits_the_limit ... FAILED
test tray::menu::tests::quit_is_always_enabled ... FAILED
test tray::menu::tests::unknown_id_is_not_a_command ... FAILED

failures:

---- tray::menu::tests::clear_all_is_enabled_only_with_cards stdout ----

thread 'tray::menu::tests::clear_all_is_enabled_only_with_cards' (24312) panicked at src\tray\menu.rs:68:5:
not yet implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- tray::menu::tests::tooltip_for_zero_one_and_many stdout ----

thread 'tray::menu::tests::tooltip_for_zero_one_and_many' (23404) panicked at src\tray\menu.rs:74:5:
not yet implemented

---- tray::menu::tests::separator_comes_before_quit stdout ----

thread 'tray::menu::tests::separator_comes_before_quit' (2620) panicked at src\tray\menu.rs:68:5:
not yet implemented

---- tray::menu::tests::ids_round_trip_through_commands stdout ----

thread 'tray::menu::tests::ids_round_trip_through_commands' (19036) panicked at src\tray\menu.rs:37:5:
not yet implemented

---- tray::menu::tests::retry_is_enabled_unless_access_is_allowed stdout ----

thread 'tray::menu::tests::retry_is_enabled_unless_access_is_allowed' (24248) panicked at src\tray\menu.rs:68:5:
not yet implemented

---- tray::menu::tests::tooltip_fits_the_limit stdout ----

thread 'tray::menu::tests::tooltip_fits_the_limit' (18640) panicked at src\tray\menu.rs:74:5:
not yet implemented

---- tray::menu::tests::quit_is_always_enabled stdout ----

thread 'tray::menu::tests::quit_is_always_enabled' (21548) panicked at src\tray\menu.rs:68:5:
not yet implemented

---- tray::menu::tests::unknown_id_is_not_a_command stdout ----

thread 'tray::menu::tests::unknown_id_is_not_a_command' (23888) panicked at src\tray\menu.rs:31:5:
not yet implemented


failures:
    tray::menu::tests::clear_all_is_enabled_only_with_cards
    tray::menu::tests::ids_round_trip_through_commands
    tray::menu::tests::quit_is_always_enabled
    tray::menu::tests::retry_is_enabled_unless_access_is_allowed
    tray::menu::tests::separator_comes_before_quit
    tray::menu::tests::tooltip_fits_the_limit
    tray::menu::tests::tooltip_for_zero_one_and_many
    tray::menu::tests::unknown_id_is_not_a_command

test result: FAILED. 0 passed; 8 failed; 0 ignored; 0 measured; 89 filtered out; finished in 0.00s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-98318375a018c1b2.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib tray::menu::

running 8 tests
test tray::menu::tests::clear_all_is_enabled_only_with_cards ... ok
test tray::menu::tests::ids_round_trip_through_commands ... ok
test tray::menu::tests::separator_comes_before_quit ... ok
test tray::menu::tests::unknown_id_is_not_a_command ... ok
test tray::menu::tests::tooltip_for_zero_one_and_many ... ok
test tray::menu::tests::retry_is_enabled_unless_access_is_allowed ... ok
test tray::menu::tests::quit_is_always_enabled ... ok
test tray::menu::tests::tooltip_fits_the_limit ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 89 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1221-tray-icon-and-menu)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.11s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-98318375a018c1b2.exe)
exit 0
```

