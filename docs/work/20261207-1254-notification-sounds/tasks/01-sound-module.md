---
id: 01
status: done
blocked_by: []
owns: [src/sound.rs, src/lib.rs, Cargo.toml, Cargo.lock, assets/sounds/wav]
verify: cargo test --locked --lib sound:: -- --include-ignored
test_first: true
---

# The tone list and playing a tone

## Goal

`sound` knows the eight tones, carries their WAV bytes inside the program, and plays one asynchronously.

## Acceptance

- [x] `cargo test --locked --lib sound:: -- --include-ignored` passes with every test named below
- [x] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [x] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. The eight WAV files and their `NOTICE.md` are already in `assets/sounds/wav/` (the lead copied them); do not change their contents. `src/lib.rs` gains `pub mod sound;`. `Cargo.toml` gains the `windows` feature `Win32_Media_Audio` (and any it needs), no new crate.

`src/sound.rs` public items:

- `#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum Tone { Acrux, Adara, Altair, Alya, Antares, #[default] Argon, Capella, Vega }` with `pub const ALL: [Tone; 8]` in that order, `pub fn name(self) -> &'static str` (lowercase: `acrux` ... `vega`), `pub fn parse(text: &str) -> Option<Tone>` (exactly those names, case-insensitive), `pub fn label(self) -> &'static str` (`Acrux` ... `Vega`), `pub fn bytes(self) -> &'static [u8]` returning `include_bytes!("../assets/sounds/wav/aosp-<name>.wav")`.
- `pub fn play(tone: Tone)`: `PlaySoundW` with the pointer to `bytes()` as the sound name and `SND_MEMORY | SND_ASYNC | SND_NODEFAULT`; the result is ignored. The data is `'static`, so it outlives the asynchronous playback (say so in the SAFETY comment).
- `pub fn try_play(tone: Tone) -> bool`: the same call, returning whether the API reported success (used by `play` and by the test).
- No `unwrap` or `expect` in non-test code.

Tests: `names_round_trip_through_parse`, `labels_are_capitalised_names`, `default_tone_is_argon`, `every_tone_is_a_pcm_wav` (for each tone: bytes start `RIFF`, bytes 8..12 are `WAVE`, the `fmt ` chunk has format tag 1, 1 channel and 16 bits per sample, and there is a non-empty `data` chunk; write a small test-only chunk walker), and the ignored `playing_a_tone_reports_success` (`#[ignore = "needs an audio session"]`: `try_play(Tone::Argon)` is true).

## Evidence

```text
$ cargo test --locked --lib sound:: -- --include-ignored

running 5 tests
test sound::tests::default_tone_is_argon ... ok
test sound::tests::labels_are_capitalised_names ... ok
test sound::tests::every_tone_is_a_pcm_wav ... FAILED
test sound::tests::names_round_trip_through_parse ... FAILED
test sound::tests::playing_a_tone_reports_success ... FAILED

failures:

---- sound::tests::every_tone_is_a_pcm_wav stdout ----

thread 'sound::tests::every_tone_is_a_pcm_wav' (2584) panicked at src\sound.rs:126:13:
: file too short
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- sound::tests::names_round_trip_through_parse stdout ----

thread 'sound::tests::names_round_trip_through_parse' (24028) panicked at src\sound.rs:96:13:
assertion `left == right` failed
  left: ""
 right: "acrux"

---- sound::tests::playing_a_tone_reports_success stdout ----

thread 'sound::tests::playing_a_tone_reports_success' (22840) panicked at src\sound.rs:155:9:
assertion failed: try_play(Tone::Argon)


failures:
    sound::tests::every_tone_is_a_pcm_wav
    sound::tests::names_round_trip_through_parse
    sound::tests::playing_a_tone_reports_success

test result: FAILED. 2 passed; 3 failed; 0 ignored; 0 measured; 163 filtered out; finished in 0.00s

    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-2f842895c55c9f30.exe)
error: test failed, to rerun pass `--lib`
exit 101
```

```text
$ cargo test --locked --lib sound:: -- --include-ignored

running 5 tests
test sound::tests::default_tone_is_argon ... ok
test sound::tests::every_tone_is_a_pcm_wav ... ok
test sound::tests::labels_are_capitalised_names ... ok
test sound::tests::names_round_trip_through_parse ... ok
test sound::tests::playing_a_tone_reports_success ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 163 filtered out; finished in 0.01s

   Compiling windows v0.61.3
   Compiling toastdeck v0.1.0 (G:\NakornCode\git\toastdeck\.loom\worktrees\20261207-1254-notification-sounds)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 17.39s
     Running unittests src\lib.rs (G:\NakornCode\git\toastdeck\target\debug\deps\toastdeck-7ceace5f34d15eac.exe)
exit 0
```

