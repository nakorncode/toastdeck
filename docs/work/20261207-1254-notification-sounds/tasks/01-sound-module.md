---
id: 01
status: open
blocked_by: []
owns: [src/sound.rs, src/lib.rs, Cargo.toml, Cargo.lock, assets/sounds/wav]
verify: cargo test --locked --lib sound:: -- --include-ignored
test_first: true
---

# The tone list and playing a tone

## Goal

`sound` knows the eight tones, carries their WAV bytes inside the program, and plays one asynchronously.

## Acceptance

- [ ] `cargo test --locked --lib sound:: -- --include-ignored` passes with every test named below
- [ ] `cargo tree --locked --depth 1` lists `windows` as the only runtime dependency
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. The eight WAV files and their `NOTICE.md` are already in `assets/sounds/wav/` (the lead copied them); do not change their contents. `src/lib.rs` gains `pub mod sound;`. `Cargo.toml` gains the `windows` feature `Win32_Media_Audio` (and any it needs), no new crate.

`src/sound.rs` public items:

- `#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum Tone { Acrux, Adara, Altair, Alya, Antares, #[default] Argon, Capella, Vega }` with `pub const ALL: [Tone; 8]` in that order, `pub fn name(self) -> &'static str` (lowercase: `acrux` ... `vega`), `pub fn parse(text: &str) -> Option<Tone>` (exactly those names, case-insensitive), `pub fn label(self) -> &'static str` (`Acrux` ... `Vega`), `pub fn bytes(self) -> &'static [u8]` returning `include_bytes!("../assets/sounds/wav/aosp-<name>.wav")`.
- `pub fn play(tone: Tone)`: `PlaySoundW` with the pointer to `bytes()` as the sound name and `SND_MEMORY | SND_ASYNC | SND_NODEFAULT`; the result is ignored. The data is `'static`, so it outlives the asynchronous playback (say so in the SAFETY comment).
- `pub fn try_play(tone: Tone) -> bool`: the same call, returning whether the API reported success (used by `play` and by the test).
- No `unwrap` or `expect` in non-test code.

Tests: `names_round_trip_through_parse`, `labels_are_capitalised_names`, `default_tone_is_argon`, `every_tone_is_a_pcm_wav` (for each tone: bytes start `RIFF`, bytes 8..12 are `WAVE`, the `fmt ` chunk has format tag 1, 1 channel and 16 bits per sample, and there is a non-empty `data` chunk; write a small test-only chunk walker), and the ignored `playing_a_tone_reports_success` (`#[ignore = "needs an audio session"]`: `try_play(Tone::Argon)` is true).

## Evidence

