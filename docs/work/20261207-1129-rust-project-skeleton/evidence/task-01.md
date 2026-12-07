# Evidence of task 01

```text
$ cargo test --locked --test smoke
error: could not find `Cargo.toml` in `G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1129-rust-project-skeleton` or any parent directory
exit 101
```

```text
$ cargo test --locked --test smoke

running 2 tests
test run_exits_zero ... ok
test version_matches_manifest ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1129-rust-project-skeleton)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.29s
     Running tests\smoke.rs (G:/NakornCode/git/toastdeck/target\debug\deps\smoke-d4f1bc083c0fef4b.exe)
exit 0
```
