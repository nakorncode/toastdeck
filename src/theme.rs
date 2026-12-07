//! The colour palettes of the overlay and the theme choice that picks one.
//!
//! The palettes are plain data, so the readability rules can be tested on any machine. Only
//! [`system_is_light`] touches the registry, and it only reads it.

use windows::core::PCWSTR;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

/// The key under HKEY_CURRENT_USER that holds the Windows personalisation values.
const PERSONALIZE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";

/// The DWORD under [`PERSONALIZE_KEY`] that is zero when Windows apps use the dark theme.
const APPS_USE_LIGHT_THEME: &str = "AppsUseLightTheme";

/// The theme the user chose: follow Windows, always light, or always dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ThemeChoice {
    /// Follow the Windows app theme; the default.
    #[default]
    System,
    /// Always the light palette.
    Light,
    /// Always the dark palette.
    Dark,
}

impl ThemeChoice {
    /// Every choice, in the order the tray menu lists them.
    pub const ALL: [ThemeChoice; 3] = [ThemeChoice::System, ThemeChoice::Light, ThemeChoice::Dark];

    /// The text spelling used in the settings file, such as `dark`.
    pub fn name(self) -> &'static str {
        match self {
            ThemeChoice::System => "system",
            ThemeChoice::Light => "light",
            ThemeChoice::Dark => "dark",
        }
    }

    /// Parses a spelling produced by [`ThemeChoice::name`], ignoring case; any other text gives `None`.
    pub fn parse(text: &str) -> Option<ThemeChoice> {
        ThemeChoice::ALL
            .into_iter()
            .find(|choice| choice.name().eq_ignore_ascii_case(text))
    }

    /// The label shown in the tray menu, such as `Dark`.
    pub fn label(self) -> &'static str {
        match self {
            ThemeChoice::System => "System",
            ThemeChoice::Light => "Light",
            ThemeChoice::Dark => "Dark",
        }
    }
}

/// A colour as red, green, blue and alpha, each from 0.0 to 1.0.
pub type Colour = [f32; 4];

/// The colours of one theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// The card background.
    pub card: Colour,
    /// The card background under the pointer.
    pub card_hover: Colour,
    /// The card border.
    pub border: Colour,
    /// The main text.
    pub text: Colour,
    /// The secondary text.
    pub muted: Colour,
    /// The accent used for highlights.
    pub accent: Colour,
    /// The header bar background.
    pub header: Colour,
    /// The button background.
    pub button: Colour,
    /// The button background under the pointer.
    pub button_hover: Colour,
    /// The close button background under the pointer.
    pub close_hover: Colour,
    /// The shadow under a card.
    pub shadow: Colour,
}

/// Builds a colour from a `0xRRGGBB` value and an alpha.
pub const fn hex(rgb: u32, alpha: f32) -> Colour {
    [
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
        alpha,
    ]
}

/// The dark palette.
pub const DARK: Palette = Palette {
    card: hex(0x1F2430, 0.96),
    card_hover: hex(0x2A3140, 0.98),
    border: hex(0x3A4256, 1.0),
    text: hex(0xF7F8FC, 1.0),
    muted: hex(0xAAB2C5, 1.0),
    accent: hex(0x818CF8, 1.0),
    header: hex(0x171B24, 0.94),
    button: hex(0x2F3748, 1.0),
    button_hover: hex(0x3D4760, 1.0),
    close_hover: hex(0xFFFFFF, 0.16),
    shadow: hex(0x000000, 0.28),
};

/// The light palette.
pub const LIGHT: Palette = Palette {
    card: hex(0xFFFFFF, 0.97),
    card_hover: hex(0xF1F2FA, 1.0),
    border: hex(0xD5D8E6, 1.0),
    text: hex(0x171A24, 1.0),
    muted: hex(0x555C70, 1.0),
    accent: hex(0x4F46E5, 1.0),
    header: hex(0xF4F5FB, 0.96),
    button: hex(0xE3E5F2, 1.0),
    button_hover: hex(0xD3D6EB, 1.0),
    close_hover: hex(0x000000, 0.08),
    shadow: hex(0x000000, 0.18),
};

/// The WCAG contrast ratio of two opaque colours; the alpha of both is ignored.
pub fn contrast(foreground: Colour, background: Colour) -> f32 {
    let (a, b) = (luminance(foreground), luminance(background));
    let (lighter, darker) = if a >= b { (a, b) } else { (b, a) };
    (lighter + 0.05) / (darker + 0.05)
}

/// The relative luminance of an opaque colour, from its linear red, green and blue.
fn luminance(colour: Colour) -> f32 {
    let [red, green, blue, _] = colour.map(linear);
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

/// Undoes the sRGB gamma of one channel, as WCAG defines it.
fn linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

/// The palette to draw with for `choice`, given whether the system theme is light.
pub fn resolve(choice: ThemeChoice, system_is_light: bool) -> &'static Palette {
    match choice {
        ThemeChoice::Light => &LIGHT,
        ThemeChoice::Dark => &DARK,
        ThemeChoice::System if system_is_light => &LIGHT,
        ThemeChoice::System => &DARK,
    }
}

/// Whether Windows apps use the light theme. Any failure to read the setting gives `false`.
pub fn system_is_light() -> bool {
    let subkey: Vec<u16> = PERSONALIZE_KEY
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let name: Vec<u16> = APPS_USE_LIGHT_THEME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut value: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    // SAFETY: the subkey and the name are NUL-terminated and live for the call. The data buffer is
    // a u32 and `size` is its byte length, and both are valid for the call. The call only reads.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(name.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(std::ptr::from_mut(&mut value).cast()),
            Some(&mut size),
        )
    };
    light_from_value((status == ERROR_SUCCESS).then_some(value))
}

/// Reads the `AppsUseLightTheme` value: a non-zero DWORD is light, and a missing value is dark.
pub fn light_from_value(value: Option<u32>) -> bool {
    value.map(|v| v != 0).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The least contrast body text may have against its background.
    const TEXT_RATIO: f32 = 4.5;
    /// The least contrast an accent may have against a card.
    const ACCENT_RATIO: f32 = 3.0;

    /// Asserts that `foreground` reads against `background` at `least` contrast.
    fn assert_readable(name: &str, foreground: Colour, background: Colour, least: f32) {
        let ratio = contrast(foreground, background);
        assert!(
            ratio >= least,
            "{name}: contrast {ratio:.2} is below {least}"
        );
    }

    #[test]
    fn theme_names_round_trip() {
        let names: Vec<&str> = ThemeChoice::ALL.iter().map(|c| c.name()).collect();
        assert_eq!(names, ["system", "light", "dark"]);
        for choice in ThemeChoice::ALL {
            assert_eq!(ThemeChoice::parse(choice.name()), Some(choice));
        }
        assert_eq!(ThemeChoice::parse("DARK"), Some(ThemeChoice::Dark));
        assert_eq!(ThemeChoice::parse("Light"), Some(ThemeChoice::Light));
        assert_eq!(ThemeChoice::parse("blue"), None);
        assert_eq!(ThemeChoice::parse(""), None);
        let labels: Vec<&str> = ThemeChoice::ALL.iter().map(|c| c.label()).collect();
        assert_eq!(labels, ["System", "Light", "Dark"]);
        assert_eq!(ThemeChoice::default(), ThemeChoice::System);
    }

    #[test]
    fn resolve_follows_choice_and_system() {
        assert_eq!(resolve(ThemeChoice::System, true), &LIGHT);
        assert_eq!(resolve(ThemeChoice::System, false), &DARK);
        assert_eq!(resolve(ThemeChoice::Light, true), &LIGHT);
        assert_eq!(resolve(ThemeChoice::Light, false), &LIGHT);
        assert_eq!(resolve(ThemeChoice::Dark, true), &DARK);
        assert_eq!(resolve(ThemeChoice::Dark, false), &DARK);
    }

    #[test]
    fn contrast_of_black_and_white_is_21() {
        let white = [1.0, 1.0, 1.0, 1.0];
        let black = [0.0, 0.0, 0.0, 1.0];
        let ratio = contrast(white, black);
        assert!((ratio - 21.0).abs() < 0.01, "ratio {ratio}");
        assert!((contrast(black, white) - ratio).abs() < 1e-6);
        let faded = [0.0, 0.0, 0.0, 0.3];
        assert!((contrast(white, faded) - 21.0).abs() < 0.01);
    }

    #[test]
    fn dark_text_and_muted_are_readable() {
        let palette = DARK;
        for background in [palette.card, palette.card_hover] {
            assert_readable("text on card", palette.text, background, TEXT_RATIO);
            assert_readable("muted on card", palette.muted, background, TEXT_RATIO);
        }
        for background in [palette.header, palette.button, palette.button_hover] {
            assert_readable("text on bar", palette.text, background, TEXT_RATIO);
        }
    }

    #[test]
    fn light_text_and_muted_are_readable() {
        let palette = LIGHT;
        for background in [palette.card, palette.card_hover] {
            assert_readable("text on card", palette.text, background, TEXT_RATIO);
            assert_readable("muted on card", palette.muted, background, TEXT_RATIO);
        }
        for background in [palette.header, palette.button, palette.button_hover] {
            assert_readable("text on bar", palette.text, background, TEXT_RATIO);
        }
    }

    #[test]
    fn accent_is_visible_on_both_cards() {
        for palette in [DARK, LIGHT] {
            assert_readable("accent on card", palette.accent, palette.card, ACCENT_RATIO);
        }
    }

    #[test]
    fn light_from_value_reads_zero_as_dark() {
        assert!(!light_from_value(Some(0)));
        assert!(light_from_value(Some(1)));
        assert!(light_from_value(Some(2)));
        assert!(!light_from_value(None));
    }
}
