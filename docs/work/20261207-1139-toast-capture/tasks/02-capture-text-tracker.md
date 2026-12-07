---
id: 02
status: done
blocked_by: [01]
owns: [src/capture/mod.rs, src/capture/text.rs, src/capture/tracker.rs, src/lib.rs]
verify: cargo test --locked --lib capture::
test_first: true
---

# Capture text rules and the seen-ids tracker

## Goal

The library has a `capture` module with the pure rules that turn Windows toast text into a title and body, name the card id, and report which Windows notification ids are new.

## Acceptance

- [x] `cargo test --locked --lib capture::` passes with every test named below
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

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

```text
$ cargo test --locked --lib capture::
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1139-toast-capture)
warning: unused import: `super::*`
 --> src\capture\text.rs:3:9
  |
3 |     use super::*;
  |         ^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

warning: unused import: `super::*`
 --> src\capture\tracker.rs:3:9
  |
3 |     use super::*;
  |         ^^^^^^^^

error[E0425]: cannot find function `toast_id` in this scope
  --> src\capture\text.rs:11:20
   |
11 |         assert_eq!(toast_id(42), "windows-42");
   |                    ^^^^^^^^ not found in this scope

error[E0425]: cannot find function `title_and_body` in this scope
  --> src\capture\text.rs:16:29
   |
16 |         let (title, body) = title_and_body(&lines(&["first", "second", "third"]), Some("Mail"), 9);
   |                             ^^^^^^^^^^^^^^ not found in this scope

error[E0425]: cannot find function `title_and_body` in this scope
  --> src\capture\text.rs:23:29
   |
23 |         let (title, body) = title_and_body(&[], Some("Mail"), 7);
   |                             ^^^^^^^^^^^^^^ not found in this scope

error[E0425]: cannot find function `title_and_body` in this scope
  --> src\capture\text.rs:30:29
   |
30 |         let (title, body) = title_and_body(&[], None, 7);
   |                             ^^^^^^^^^^^^^^ not found in this scope

error[E0425]: cannot find function `title_and_body` in this scope
  --> src\capture\text.rs:37:29
   |
37 |         let (title, body) = title_and_body(&lines(&["Hello"]), Some("Mail"), 7);
   |                             ^^^^^^^^^^^^^^ not found in this scope

error[E0425]: cannot find function `title_and_body` in this scope
  --> src\capture\text.rs:44:29
   |
44 |         let (title, body) = title_and_body(&lines(&["Hello"]), None, 7);
   |                             ^^^^^^^^^^^^^^ not found in this scope

error[E0433]: cannot find type `Tracker` in this scope
 --> src\capture\tracker.rs:7:27
  |
7 |         let mut tracker = Tracker::new();
  |                           ^^^^^^^ use of undeclared type `Tracker`

error[E0433]: cannot find type `Tracker` in this scope
  --> src\capture\tracker.rs:13:27
   |
13 |         let mut tracker = Tracker::new();
   |                           ^^^^^^^ use of undeclared type `Tracker`

error[E0433]: cannot find type `Tracker` in this scope
  --> src\capture\tracker.rs:20:27
   |
20 |         let mut tracker = Tracker::new();
   |                           ^^^^^^^ use of undeclared type `Tracker`

error[E0433]: cannot find type `Tracker` in this scope
  --> src\capture\tracker.rs:27:27
   |
27 |         let mut tracker = Tracker::new();
   |                           ^^^^^^^ use of undeclared type `Tracker`

error[E0433]: cannot find type `Tracker` in this scope
  --> src\capture\tracker.rs:33:27
   |
33 |         let mut tracker = Tracker::new();
   |                           ^^^^^^^ use of undeclared type `Tracker`

error[E0433]: cannot find type `Tracker` in this scope
  --> src\capture\tracker.rs:39:27
   |
39 |         let mut tracker = Tracker::new();
   |                           ^^^^^^^ use of undeclared type `Tracker`

Some errors have detailed explanations: E0425, E0433.
For more information about an error, try `rustc --explain E0425`.
warning: `toastdeck` (lib test) generated 2 warnings
error: could not compile `toastdeck` (lib test) due to 12 previous errors; 2 warnings emitted
exit 101
```

```text
$ cargo test --locked --lib capture::

running 12 tests
test capture::text::tests::no_text_and_no_app_uses_fallback_title ... ok
test capture::text::tests::no_text_uses_app_name_and_id ... ok
test capture::tracker::tests::an_id_missing_for_a_moment_is_not_reported_again ... ok
test capture::text::tests::single_line_with_app_name ... ok
test capture::text::tests::toast_id_has_windows_prefix ... ok
test capture::tracker::tests::an_id_is_reported_once ... ok
test capture::text::tests::rest_of_the_lines_form_the_body ... ok
test capture::tracker::tests::duplicates_in_one_call_are_reported_once ... ok
test capture::tracker::tests::fresh_before_seed_reports_everything ... ok
test capture::tracker::tests::seeded_ids_are_not_fresh ... ok
test capture::tracker::tests::order_of_input_is_kept ... ok
test capture::text::tests::single_line_without_app_name ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.00s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-d04a6b400be0cf33.exe)
exit 0
```

