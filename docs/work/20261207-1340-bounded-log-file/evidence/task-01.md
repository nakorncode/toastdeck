# Evidence of task 01

```text
$ cargo test --locked --lib logfile

running 7 tests
test logfile::tests::format_line_replaces_control_characters_with_spaces ... FAILED
test logfile::tests::format_line_cuts_a_long_multibyte_message_on_a_character_boundary ... FAILED
test logfile::tests::format_line_uses_zero_padded_fields ... FAILED
test logfile::tests::many_lines_keep_both_files_within_the_limit ... FAILED
test logfile::tests::append_creates_the_folder_and_appends_twice ... FAILED
test logfile::tests::a_failed_rename_empties_the_current_file ... FAILED
test logfile::tests::rotation_moves_the_full_file_and_replaces_an_older_one ... FAILED

failures:

---- logfile::tests::format_line_replaces_control_characters_with_spaces stdout ----

thread 'logfile::tests::format_line_replaces_control_characters_with_spaces' (24476) panicked at src\logfile.rs:40:5:
not yet implemented

---- logfile::tests::format_line_cuts_a_long_multibyte_message_on_a_character_boundary stdout ----

thread 'logfile::tests::format_line_cuts_a_long_multibyte_message_on_a_character_boundary' (22096) panicked at src\logfile.rs:40:5:
not yet implemented
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- logfile::tests::format_line_uses_zero_padded_fields stdout ----

thread 'logfile::tests::format_line_uses_zero_padded_fields' (3420) panicked at src\logfile.rs:40:5:
not yet implemented

---- logfile::tests::many_lines_keep_both_files_within_the_limit stdout ----

thread 'logfile::tests::many_lines_keep_both_files_within_the_limit' (20436) panicked at src\logfile.rs:40:5:
not yet implemented

---- logfile::tests::append_creates_the_folder_and_appends_twice stdout ----

thread 'logfile::tests::append_creates_the_folder_and_appends_twice' (20568) panicked at src\logfile.rs:49:5:
not yet implemented

---- logfile::tests::a_failed_rename_empties_the_current_file stdout ----

thread 'logfile::tests::a_failed_rename_empties_the_current_file' (20180) panicked at src\logfile.rs:49:5:
not yet implemented

---- logfile::tests::rotation_moves_the_full_file_and_replaces_an_older_one stdout ----

thread 'logfile::tests::rotation_moves_the_full_file_and_replaces_an_older_one' (22556) panicked at src\logfile.rs:49:5:
not yet implemented


failures:
    logfile::tests::a_failed_rename_empties_the_current_file
    logfile::tests::append_creates_the_folder_and_appends_twice
    logfile::tests::format_line_cuts_a_long_multibyte_message_on_a_character_boundary
    logfile::tests::format_line_replaces_control_characters_with_spaces
    logfile::tests::format_line_uses_zero_padded_fields
    logfile::tests::many_lines_keep_both_files_within_the_limit
    logfile::tests::rotation_moves_the_full_file_and_replaces_an_older_one

test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 203 filtered out; finished in 0.00s

   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.27
   Compiling windows-link v0.1.3
   Compiling serde_core v1.0.229
   Compiling winnow v1.0.5
   Compiling version_check v0.9.5
   Compiling windows-strings v0.4.2
   Compiling windows-result v0.3.4
   Compiling windows-threading v0.1.0
   Compiling toml_parser v1.1.7+spec-1.1.0
   Compiling syn v2.0.119
   Compiling serde_spanned v1.1.3
   Compiling toml_datetime v1.1.3+spec-1.1.0
   Compiling toml v1.2.3+spec-1.1.0
   Compiling winresource v0.1.34
   Compiling windows-interface v0.59.3
   Compiling windows-implement v0.60.2
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1340-bounded-log-file)
   Compiling windows-core v0.61.2
   Compiling windows-numerics v0.2.0
   Compiling windows-future v0.2.1
   Compiling windows-collections v0.2.0
   Compiling windows v0.61.3
warning: unused variable: `stamp`
  --> src\logfile.rs:39:20
   |
39 | pub fn format_line(stamp: Stamp, message: &str) -> String {
   |                    ^^^^^ help: if this is intentional, prefix it with an underscore: `_stamp`
   |
   = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: unused variable: `message`
  --> src\logfile.rs:39:34
   |
39 | pub fn format_line(stamp: Stamp, message: &str) -> String {
   |                                  ^^^^^^^ help: if this is intentional, prefix it with an underscore: `_message`

warning: unused variable: `dir`
  --> src\logfile.rs:48:18
   |
48 | pub fn append_to(dir: &Path, line: &str, max_bytes: u64) -> io::Result<()> {
   |                  ^^^ help: if this is intentional, prefix it with an underscore: `_dir`

warning: unused variable: `line`
  --> src\logfile.rs:48:30
   |
48 | pub fn append_to(dir: &Path, line: &str, max_bytes: u64) -> io::Result<()> {
   |                              ^^^^ help: if this is intentional, prefix it with an underscore: `_line`

warning: unused variable: `max_bytes`
  --> src\logfile.rs:48:42
   |
48 | pub fn append_to(dir: &Path, line: &str, max_bytes: u64) -> io::Result<()> {
   |                                          ^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_max_bytes`

warning: unused variable: `message`
  --> src\logfile.rs:56:14
   |
56 | pub fn write(message: &str) {
   |              ^^^^^^^ help: if this is intentional, prefix it with an underscore: `_message`

warning: `toastdeck` (lib test) generated 6 warnings (run `cargo fix --lib -p toastdeck --tests` to apply 6 suggestions)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 32.20s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-bb89903d31c37def.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib logfile

running 7 tests
test logfile::tests::format_line_replaces_control_characters_with_spaces ... ok
test logfile::tests::format_line_uses_zero_padded_fields ... ok
test logfile::tests::format_line_cuts_a_long_multibyte_message_on_a_character_boundary ... ok
test logfile::tests::append_creates_the_folder_and_appends_twice ... ok
test logfile::tests::a_failed_rename_empties_the_current_file ... ok
test logfile::tests::rotation_moves_the_full_file_and_replaces_an_older_one ... ok
test logfile::tests::many_lines_keep_both_files_within_the_limit ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 205 filtered out; finished in 0.28s

   Compiling windows v0.61.3
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1340-bounded-log-file)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 18.93s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-69f2f37b9ee6ff46.exe)
exit 0
```
