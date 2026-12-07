# toastdeck

Windows shows a toast notification for a few seconds and then it is gone, one at a time. If you were away from your PC, you cannot tell what happened. toastdeck keeps your notifications on screen as a stack of cards until you dismiss them, so you come back to everything you missed.

## Status

Early development. The repository holds the project skeleton only; the features below are planned, not built. See [docs/ROADMAP.md](docs/ROADMAP.md).

Planned:

- capture Windows toast notifications and keep them as cards on screen
- a tray icon with settings: start with Windows, how long a card stays (default: until dismissed), sound
- free notification sounds

## Build

You need Windows and the stable Rust toolchain.

```
cargo build --release --locked
```

The executable is `target/release/toastdeck.exe`. The checks that CI runs are the ones to run before a pull request:

```
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Dependencies

toastdeck stays light. The runtime may depend on the `windows` crate only; everything else is the standard library or a small module in this repository. See [the decision record](docs/decisions/20261207-1129-runtime-dependency-policy.md) before adding a dependency.

## License

MIT, see [LICENSE](LICENSE). The notification sounds in `assets/sounds/aosp/` are Apache 2.0, see the notice next to them.
