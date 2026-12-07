---
id: 01
status: open
blocked_by: []
owns: [src/theme.rs, src/lib.rs, src/settings.rs, src/tray/menu.rs, src/app.rs]
verify: cargo test --locked --lib -- theme:: settings:: tray::menu:: app::
test_first: true
---

# The palettes, the theme setting and its menu

## Goal

Two readable palettes, a saved theme choice in the tray menu, and the Windows app theme can be read.

## Acceptance

- [ ] `cargo test --locked --lib -- theme:: settings:: tray::menu:: app::` passes with every test named below and the existing ones
- [ ] `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --all --check` pass

## Notes

Work in the worktree folder you were given. Set `$env:CARGO_TARGET_DIR = 'G:\NakornCode\git\toastdeck\target'`. Tests first. Write scratch output outside the repo. Read `src/settings.rs`, `src/tray/menu.rs`, `src/app.rs`, `src/overlay/window.rs` (the current colour constants near the top), `src/autostart.rs` (registry style). Never write to the registry here (reading only), never touch `%APPDATA%`. No new crate; `Cargo.toml` needs no change if the registry feature is already there.

`src/theme.rs` (`pub mod theme;` in `src/lib.rs`):
- `pub enum ThemeChoice { System, Light, Dark }` (derive Clone, Copy, Debug, PartialEq, Eq, Default with `System`), `ALL: [ThemeChoice; 3]` in that order, `name` (`system`, `light`, `dark`), `parse` (those names, case-insensitive), `label` (`System`, `Light`, `Dark`).
- `pub type Colour = [f32; 4];` (red, green, blue, alpha, each 0.0 to 1.0).
- `pub struct Palette { pub card: Colour, pub card_hover: Colour, pub border: Colour, pub text: Colour, pub muted: Colour, pub accent: Colour, pub header: Colour, pub button: Colour, pub button_hover: Colour, pub close_hover: Colour, pub shadow: Colour }` (derive Clone, Copy, Debug, PartialEq).
- `pub const DARK: Palette` and `pub const LIGHT: Palette`. Dark: card `#1F2430` at 0.96, hover `#2A3140` at 0.98, border `#3A4256`, text `#F7F8FC`, muted `#AAB2C5`, accent `#818CF8`, header `#171B24` at 0.94, button `#2F3748`, button hover `#3D4760`, close hover white at 0.16, shadow black at 0.28. Light: card `#FFFFFF` at 0.97, hover `#F1F2FA`, border `#D5D8E6`, text `#171A24`, muted `#555C70`, accent `#4F46E5`, header `#F4F5FB` at 0.96, button `#E3E5F2`, button hover `#D3D6EB`, close hover black at 0.08, shadow black at 0.18. Provide a `const fn hex(rgb: u32, alpha: f32) -> Colour` helper.
- `pub fn contrast(foreground: Colour, background: Colour) -> f32`: the WCAG contrast ratio of the two opaque colours (alpha ignored), with the sRGB linearisation.
- `pub fn resolve(choice: ThemeChoice, system_is_light: bool) -> &'static Palette`.
- `pub fn system_is_light() -> bool`: reads the DWORD `AppsUseLightTheme` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize` with `RegGetValueW`; any failure gives `false` (dark). The pure part `pub fn light_from_value(value: Option<u32>) -> bool` is `value.map(|v| v != 0).unwrap_or(false)`.
- Tests: `theme_names_round_trip`, `resolve_follows_choice_and_system`, `contrast_of_black_and_white_is_21`, `dark_text_and_muted_are_readable` (text and muted against card, card_hover; text against header and button, button_hover: each at least 4.5), `light_text_and_muted_are_readable` (same pairs), `accent_is_visible_on_both_cards` (accent against card at least 3.0), `light_from_value_reads_zero_as_dark`. If a listed colour fails a threshold, adjust that colour slightly and say so in your report.

`src/settings.rs`: `Settings` gains `pub theme: ThemeChoice` (default `System`), key `theme`; tests `theme_is_parsed_and_rendered`; update the existing default and round-trip tests.

`src/tray/menu.rs`: `TrayCommand::SetTheme(ThemeChoice)`, `pub const ID_THEME_BASE: u32 = 1400;` (base + index in `ThemeChoice::ALL`), a `Submenu "Theme"` of radio items in the `Settings` submenu after `Screen corner`; tests `theme_radio_marks_only_the_current_choice`, `theme_ids_follow_list_order`; keep `ids_are_unique` up to date.

`src/app.rs`: `Change::Theme(ThemeChoice)`, `apply_setting` handles `SetTheme` (`Change::None` for the same value); the side effect of `Change::Theme` is nothing yet (task 04 gives the palette to the overlay). Tests `set_theme_changes_and_reports`, `set_same_theme_is_none`.

## Evidence

