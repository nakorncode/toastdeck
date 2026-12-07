# toastdeck

Windows shows a toast notification for a few seconds and then it is gone, one at a time. If you were away from your PC, you cannot tell what happened. toastdeck keeps your notifications on screen as a stack of cards until you dismiss them, so you come back to everything you missed.

## Status

Early development. Toast capture, the card stack, the tray menu with its settings, the notification sounds and the installer work; there is no published release yet. See [docs/ROADMAP.md](docs/ROADMAP.md).

## Install

Run `toastdeck-setup-<version>.exe`. It asks no questions: it installs toastdeck for your account to `%LOCALAPPDATA%\Programs\toastdeck`, adds a Start menu entry and starts it. No administrator rights are needed.

The setup file is not code-signed, so Windows SmartScreen may warn about an unknown publisher.

- **Update:** run the newer setup file. It closes the running toastdeck first.
- **Remove:** use the list of installed apps in Windows Settings. This removes the program, the Start menu entry and the start-with-Windows entry. Your settings in `%APPDATA%\toastdeck` are kept; delete that folder to remove them too.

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

## Installer and releases

With [NSIS 3](https://nsis.sourceforge.io) installed, this writes the setup file to `target/installer/`:

```
powershell -ExecutionPolicy Bypass -File scripts/build-installer.ps1
```

`scripts/e2e-installer.ps1` checks the installer with a variant that only writes into a temporary folder, so it does not install anything on your machine.

To release, set the version in `Cargo.toml`, commit it together with `Cargo.lock`, and push a tag `v<version>`. The `release` workflow checks that the tag matches, builds the setup file and creates a draft release with the file and its SHA-256. Read the draft and publish it by hand.

## Command line

- `--corner <name>` sets the corner the cards stack in: `top-left`, `top-right`, `bottom-left` or `bottom-right`. Without it the saved corner is used, `bottom-right` until another is chosen.
- `--demo` shows three sample cards.
- `--dump-toasts [--out <file>]` prints captured toasts to the console, or appends them to a file. It is a developer mode and does not take `--corner` or `--demo`.

## Tray

toastdeck shows an icon in the notification area. A click on the icon opens its menu:

- `Retry notification access` asks Windows for notification access again.
- `Clear all` removes every card from the deck.
- `Quit` ends toastdeck and removes the icon.

Only one copy runs at a time; starting toastdeck while it is already running does nothing.

## Settings

The tray menu has a `Settings` submenu. Each choice takes effect at once and is saved at once:

- `Start with Windows` starts toastdeck when you sign in. It writes the `toastdeck` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, and turning it off removes that value. Default: off.
- `High priority` raises the priority of the toastdeck process. Default: off.
- `Card duration` sets how long a card stays before it goes away by itself: 10 seconds, 30 seconds, 1 minute, 5 minutes, or until dismissed. Default: until dismissed.
- `Play sound` plays a chime when a new card arrives. Default: on.
- `Sound tone` chooses the chime. Choosing a tone plays it once as a preview. Default: Argon.
- `Screen corner` sets the corner the cards stack in. Default: bottom right.
- `Theme` sets the colours of the cards to `System`, `Light` or `Dark`: `System` follows the Windows app theme and changes with it, and the other two stay as chosen. Default: System.

The settings are kept in `%APPDATA%\toastdeck\settings.txt`, one `key=value` pair per line, and are read at each start. Set the environment variable `TOASTDECK_SETTINGS_DIR` to another folder to keep the settings there instead; the end-to-end scripts use this so they never change your settings. The `--corner` option sets the corner for that run only and is not saved.

## Log

toastdeck writes its own log to `toastdeck.log` in the settings folder (`%APPDATA%\toastdeck`, or the folder set by `TOASTDECK_SETTINGS_DIR`). It records starts, stops, notification access changes and errors, and never notification content: no app names, titles or bodies. The file stays under 64 KiB; when it is full, it is moved to `toastdeck.log.1`, which replaces the older copy, so at most about 128 KiB of log is kept.

## Sounds

toastdeck plays one chime when a new card arrives, if `Play sound` is on. A card that is already on the deck does not chime again. There are eight tones: Acrux, Adara, Altair, Alya, Antares, Argon, Capella and Vega. The default is Argon.

To pick a tone, open the tray menu, choose `Settings` and then `Sound tone`, and click the tone you want. The chosen tone plays once as a preview and is saved. To turn the chime off, choose `Play sound` in the same submenu.

The tones are notification tones from the Android Open Source Project, licensed under the Apache License 2.0. See [assets/sounds/wav/NOTICE.md](assets/sounds/wav/NOTICE.md) for the notice, and [the licence text](assets/sounds/aosp/LICENSE-APACHE-2.0.txt).

## Dependencies

toastdeck stays light. The runtime may depend on the `windows` crate only; everything else is the standard library or a small module in this repository. See [the decision record](docs/decisions/20261207-1129-runtime-dependency-policy.md) before adding a dependency.

## License

MIT, see [LICENSE](LICENSE). The notification sounds in `assets/sounds/aosp/` and `assets/sounds/wav/`, which are also embedded in the executable, are Apache 2.0, see the notice next to them.
