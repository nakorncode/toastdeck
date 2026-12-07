# Contributing to toastdeck

## Requirements

- Windows 11 (Windows 10 is untested).
- The stable Rust toolchain with the MSVC target; `rust-version` in `Cargo.toml` is the oldest accepted.
- [NSIS 3](https://nsis.sourceforge.io), only for the setup file.
- Node.js, only for the document checks and the icon script.

Once per clone, turn on the commit check for the documents:

```
git config core.hooksPath .loom/hooks
```

## Build and check

```
cargo build --release --locked
```

The program is `target/release/toastdeck.exe`. Run what CI runs before a pull request:

```
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
node .loom/validate.mjs check
```

Some tests write values under their own temporary registry keys in `HKCU\Software` and remove them. They never touch the `Run` key.

The C runtime is linked statically (`.cargo/config.toml`), so the program starts on a clean Windows.

## Command line

- `--demo` shows three sample cards. It runs beside a real toastdeck and does not change the start-with-Windows entry.
- `--corner <name>` sets the corner for this run only: `top-left`, `top-right`, `bottom-left` or `bottom-right`.
- `--dump-toasts [--out <file>]` prints captured notifications to the console, or appends them to a file. The output holds notification text, so do not attach it to a public report unread. It does not take `--corner` or `--demo`.

Set `TOASTDECK_SETTINGS_DIR` to a temporary folder to keep settings and log away from your own `%APPDATA%\toastdeck`. Do this for every run you make while developing.

## End-to-end checks

These need a desktop session and are not run by CI, except the installer check in the release workflow. Quit your own toastdeck first. Run each with `powershell -ExecutionPolicy Bypass -File scripts/<name>`.

| Script | Checks | Side effects |
|---|---|---|
| `e2e-capture.ps1` | A real notification is captured | Shows one Windows notification |
| `e2e-overlay.ps1` | The cards sit in the chosen corner; `-All` for all four, `-Theme` for a theme | Shows cards, saves screenshots of the whole primary screen to `%TEMP%` |
| `e2e-tray.ps1` | Tray icon, single instance, quit, log lines | Shows the icon for a few seconds |
| `e2e-settings.ps1` | Settings are saved, applied and read again | Shows cards, plays a tone |
| `e2e-installer.ps1` | The setup file builds; a test variant installs and uninstalls | Builds the release program in `target/`; setup files and the test install go to a temporary folder |
| `check-exe-resources.ps1` | The program carries its icon and version information | None |

A screenshot can show whatever was on your screen. Look at it before you share it.

## Layout

| Path | What is there |
|---|---|
| `src/main.rs`, `src/lib.rs`, `src/cli.rs` | Entry point, startup, command line and `--dump-toasts` |
| `tests/` | Smoke tests; most tests sit beside the code in `src/` |
| `src/app.rs` | The wiring on the UI thread: deck, overlay, tray, capture, settings |
| `src/capture/` | Reading notifications; `listener.rs` talks to Windows, the rest is pure |
| `src/overlay/` | `layout.rs` places the cards (pure), `window.rs` draws them |
| `src/tray/` | `menu.rs` describes the menu (pure), `window.rs` shows it |
| `src/deck.rs`, `src/model.rs`, `src/bus.rs` | The cards, their data, and events between threads |
| `src/settings.rs`, `src/autostart.rs`, `src/instance.rs` | Settings file, start with Windows and priority, single instance |
| `src/theme.rs`, `src/anim.rs`, `src/sound.rs`, `src/logfile.rs` | Colours, animation, chimes, log |
| `installer/` | The NSIS setup script |
| `assets/` | Icons and sounds; `scripts/make-ico.mjs` builds the icon file |
| `logos/` | Logo sources |

Keep decisions that can be tested out of the window code, and test them.

## Rules

- **Dependencies:** the runtime depends on the `windows` crate only. Read [the decision record](docs/decisions/20261207-1129-runtime-dependency-policy.md) before adding one.
- **Privacy:** never log or store notification content, and treat anything a notification carries as untrusted input.
- **Sounds and other assets:** only material whose licence allows redistribution, with its notice next to it.
- **`unsafe`:** each block says why it is sound.

## Documents

Specs, decisions and research live under `docs/`: [the roadmap](docs/ROADMAP.md), [finished work](docs/work/INDEX.md) and [decisions](docs/decisions/INDEX.md). `AGENTS.md` describes the workflow that maintains them, and `node .loom/validate.mjs check` checks their layout.

## Releasing

With NSIS installed, this writes the setup file to `target/installer/`:

```
powershell -ExecutionPolicy Bypass -File scripts/build-installer.ps1
```

To release, set the version in `Cargo.toml`, commit it together with `Cargo.lock`, and push a tag `v<version>`. The `release` workflow checks that the tag matches, runs the checks, builds the setup file and creates a draft release with the file and its SHA-256. Read the draft and publish it by hand.
