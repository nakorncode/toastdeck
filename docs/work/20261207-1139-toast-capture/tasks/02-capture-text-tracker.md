---
id: 02
status: open
blocked_by: [01]
owns: [src/capture/mod.rs, src/capture/text.rs, src/capture/tracker.rs, src/lib.rs]
verify: cargo test --locked --lib capture::
test_first: true
---

# Capture text rules and the seen-ids tracker

## Goal

The library has a `capture` module with the pure rules that turn Windows toast text into a title and body, name the card id, and report which Windows notification ids are new.

## Acceptance

- [ ] `cargo test --locked --lib capture::` passes with every test named below
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. No new dependency. Tests first. `src/lib.rs` gains one line, `pub mod capture;`, placed after the existing `pub mod` lines; touch nothing else in it.

`src/capture/mod.rs`: a `//!` line and `pub mod text; pub mod tracker;`.

`src/capture/text.rs`:
- `pub fn toast_id(windows_id: u32) -> String` returns `windows-<id>`.
- `pub fn title_and_body(texts: &[String], app_name: Option<&str>, id: u32) -> (String, String)`: for no text, the title is the app name or `Windows notification` and the body is `Notification ID <id>`; for one text, the title is that text and the body is `<app name>\nNotification ID <id>` when the app name is known, else `Notification ID <id>`; for two or more, the title is the first and the body is the others joined with `\n`.
- Tests: `toast_id_has_windows_prefix` (42 gives `windows-42`), `rest_of_the_lines_form_the_body`, `no_text_uses_app_name_and_id`, `no_text_and_no_app_uses_fallback_title`, `single_line_with_app_name`, `single_line_without_app_name`.

`src/capture/tracker.rs`:
- `pub struct Tracker { seen: HashSet<u32> }`, `Tracker::new()`, `impl Default`.
- `seed(&mut self, current: &[u32])` marks ids as seen and reports nothing; `fresh(&mut self, current: &[u32]) -> Vec<u32>` returns the ids of `current` not yet seen, in the order given and without duplicates, and marks them seen. Ids are never forgotten.
- Tests: `fresh_before_seed_reports_everything`, `seeded_ids_are_not_fresh`, `an_id_is_reported_once`, `order_of_input_is_kept`, `duplicates_in_one_call_are_reported_once`, `an_id_missing_for_a_moment_is_not_reported_again` (call with `[1,2]`, then `[]`, then `[1,2]`: the third call returns nothing).

## Evidence

