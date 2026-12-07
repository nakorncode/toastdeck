//! The settings of toastdeck: the record, its text format, and loading and saving it.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::overlay::layout::Corner;
use crate::sound::Tone;
use crate::theme::ThemeChoice;

/// The file name of the settings inside the settings folder.
pub const SETTINGS_FILE: &str = "settings.txt";

/// The name of the folder under `%APPDATA%` that holds the settings file.
pub const FOLDER_NAME: &str = "toastdeck";

/// The environment variable that, when set and non-empty, replaces the settings folder.
pub const DIR_VARIABLE: &str = "TOASTDECK_SETTINGS_DIR";

/// The most of the settings file that is read; a real file is far smaller.
const MAX_FILE_BYTES: u64 = 64 * 1024;

/// How long a card stays on the overlay before it goes away by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CardDuration {
    /// Ten seconds.
    Seconds10,
    /// Thirty seconds.
    Seconds30,
    /// One minute.
    Minute,
    /// Five minutes.
    Minutes5,
    /// The card stays until the user dismisses it; the default.
    #[default]
    UntilDismissed,
}

impl CardDuration {
    /// Every duration, shortest first.
    pub const ALL: [CardDuration; 5] = [
        CardDuration::Seconds10,
        CardDuration::Seconds30,
        CardDuration::Minute,
        CardDuration::Minutes5,
        CardDuration::UntilDismissed,
    ];

    /// The text spelling used in the settings file and on the command line, such as `30s`.
    pub fn name(self) -> &'static str {
        match self {
            CardDuration::Seconds10 => "10s",
            CardDuration::Seconds30 => "30s",
            CardDuration::Minute => "1m",
            CardDuration::Minutes5 => "5m",
            CardDuration::UntilDismissed => "never",
        }
    }

    /// Parses a spelling produced by [`CardDuration::name`]; any other text gives `None`.
    pub fn parse(text: &str) -> Option<CardDuration> {
        CardDuration::ALL
            .into_iter()
            .find(|duration| duration.name() == text)
    }

    /// The label shown in the tray menu, such as `30 seconds`.
    pub fn label(self) -> &'static str {
        match self {
            CardDuration::Seconds10 => "10 seconds",
            CardDuration::Seconds30 => "30 seconds",
            CardDuration::Minute => "1 minute",
            CardDuration::Minutes5 => "5 minutes",
            CardDuration::UntilDismissed => "Until dismissed",
        }
    }

    /// How long a card stays, or `None` when it stays until dismissed.
    pub fn limit(self) -> Option<Duration> {
        match self {
            CardDuration::Seconds10 => Some(Duration::from_secs(10)),
            CardDuration::Seconds30 => Some(Duration::from_secs(30)),
            CardDuration::Minute => Some(Duration::from_secs(60)),
            CardDuration::Minutes5 => Some(Duration::from_secs(300)),
            CardDuration::UntilDismissed => None,
        }
    }
}

/// Every setting toastdeck keeps between runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// Whether toastdeck starts with Windows.
    pub start_with_windows: bool,
    /// Whether toastdeck runs with a raised process priority.
    pub high_priority: bool,
    /// How long a card stays on the overlay.
    pub card_duration: CardDuration,
    /// Whether a card plays its sound.
    pub sound: bool,
    /// The screen corner the overlay sits in.
    pub corner: Corner,
    /// The tone a new card plays when sound is on.
    pub tone: Tone,
    /// The colour theme of the overlay.
    pub theme: ThemeChoice,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            start_with_windows: false,
            high_priority: false,
            card_duration: CardDuration::UntilDismissed,
            sound: true,
            corner: Corner::default(),
            tone: Tone::default(),
            theme: ThemeChoice::default(),
        }
    }
}

/// Parses `true` or `false`; any other text gives `None`.
fn parse_bool(text: &str) -> Option<bool> {
    match text {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Reads the settings text; unknown keys and bad values are ignored and keep their defaults.
pub fn parse(text: &str) -> Settings {
    let mut settings = Settings::default();
    // Some editors save UTF-8 with a byte order mark, which is not part of the first key.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        match key {
            "start_with_windows" => {
                if let Some(flag) = parse_bool(value) {
                    settings.start_with_windows = flag;
                }
            }
            "high_priority" => {
                if let Some(flag) = parse_bool(value) {
                    settings.high_priority = flag;
                }
            }
            "sound" => {
                if let Some(flag) = parse_bool(value) {
                    settings.sound = flag;
                }
            }
            "card_duration" => {
                if let Some(duration) = CardDuration::parse(value) {
                    settings.card_duration = duration;
                }
            }
            "corner" => {
                if let Some(corner) = Corner::parse(value) {
                    settings.corner = corner;
                }
            }
            "tone" => {
                if let Some(tone) = Tone::parse(value) {
                    settings.tone = tone;
                }
            }
            "theme" => {
                if let Some(theme) = ThemeChoice::parse(value) {
                    settings.theme = theme;
                }
            }
            _ => {}
        }
    }
    settings
}

/// Turns the settings into the text stored in the settings file.
pub fn render(settings: &Settings) -> String {
    format!(
        "# toastdeck settings\n\
         start_with_windows={}\n\
         high_priority={}\n\
         card_duration={}\n\
         sound={}\n\
         corner={}\n\
         tone={}\n\
         theme={}\n",
        settings.start_with_windows,
        settings.high_priority,
        settings.card_duration.name(),
        settings.sound,
        settings.corner.name(),
        settings.tone.name(),
        settings.theme.name(),
    )
}

/// Returns the settings folder: the [`DIR_VARIABLE`] value when set and non-empty, else
/// `%APPDATA%\toastdeck`, else `None`.
pub fn settings_dir() -> Option<PathBuf> {
    dir_from(std::env::var_os(DIR_VARIABLE), std::env::var_os("APPDATA"))
}

/// Drops a value that is empty.
fn non_empty(value: Option<OsString>) -> Option<OsString> {
    value.filter(|value| !value.is_empty())
}

/// Picks the settings folder from the value of [`DIR_VARIABLE`] and of `APPDATA`.
pub fn dir_from(variable: Option<OsString>, appdata: Option<OsString>) -> Option<PathBuf> {
    if let Some(dir) = non_empty(variable) {
        return Some(PathBuf::from(dir));
    }
    non_empty(appdata).map(|appdata| PathBuf::from(appdata).join(FOLDER_NAME))
}

/// Loads the settings from `dir`; a missing or unreadable file gives the defaults.
pub fn load_from(dir: &Path) -> Settings {
    match read_start(&dir.join(SETTINGS_FILE)) {
        Ok(bytes) => parse(&String::from_utf8_lossy(&bytes)),
        Err(_) => Settings::default(),
    }
}

/// Reads at most [`MAX_FILE_BYTES`] of `path`, so a huge file cannot stop the app from starting.
fn read_start(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(MAX_FILE_BYTES)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Saves the settings into `dir`, creating the folder when needed.
pub fn save_to(dir: &Path, settings: &Settings) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let temp = dir.join(format!("{SETTINGS_FILE}.tmp"));
    fs::write(&temp, render(settings))?;
    fs::rename(&temp, dir.join(SETTINGS_FILE))
}

/// Loads the settings from the settings folder; with no folder, gives the defaults.
pub fn load() -> Settings {
    match settings_dir() {
        Some(dir) => load_from(&dir),
        None => Settings::default(),
    }
}

/// Saves the settings into the settings folder; with no folder, returns an error of kind `NotFound`.
pub fn save(settings: &Settings) -> io::Result<()> {
    match settings_dir() {
        Some(dir) => save_to(&dir, settings),
        None => Err(io::Error::new(
            io::ErrorKind::NotFound,
            "no settings folder: neither TOASTDECK_SETTINGS_DIR nor APPDATA is set",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch folder unique to one test; removed when the guard is dropped.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(test: &str) -> Scratch {
            let path = std::env::temp_dir().join(format!(
                "toastdeck-settings-test-{}-{test}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            Scratch(path)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn changed() -> Settings {
        Settings {
            start_with_windows: true,
            high_priority: true,
            card_duration: CardDuration::Minute,
            sound: false,
            corner: Corner::TopLeft,
            tone: Tone::Capella,
            theme: ThemeChoice::Dark,
        }
    }

    #[test]
    fn defaults_match_the_spec() {
        let settings = Settings::default();
        assert!(!settings.start_with_windows);
        assert!(!settings.high_priority);
        assert_eq!(settings.card_duration, CardDuration::UntilDismissed);
        assert!(settings.sound);
        assert_eq!(settings.corner, Corner::BottomRight);
        assert_eq!(settings.tone, Tone::Argon);
        assert_eq!(settings.theme, ThemeChoice::System);
        assert_eq!(CardDuration::default(), CardDuration::UntilDismissed);
    }

    #[test]
    fn theme_is_parsed_and_rendered() {
        assert_eq!(parse("theme=dark\n").theme, ThemeChoice::Dark);
        assert_eq!(parse("theme=LIGHT\n").theme, ThemeChoice::Light);
        assert_eq!(parse("theme=blue\n").theme, ThemeChoice::System);
        let settings = Settings {
            theme: ThemeChoice::Light,
            ..Settings::default()
        };
        assert!(render(&settings).contains("theme=light\n"));
    }

    #[test]
    fn tone_is_parsed_and_rendered() {
        let parsed = parse("tone=capella\n");
        assert_eq!(parsed.tone, Tone::Capella);
        assert_eq!(parse("tone=VEGA\n").tone, Tone::Vega);
        let settings = Settings {
            tone: Tone::Vega,
            ..Settings::default()
        };
        assert!(render(&settings).contains("tone=vega\n"));
    }

    #[test]
    fn bad_tone_keeps_the_default() {
        assert_eq!(parse("tone=bell\n"), Settings::default());
        assert_eq!(parse("tone=\n"), Settings::default());
    }

    #[test]
    fn render_then_parse_round_trips() {
        for settings in [Settings::default(), changed()] {
            assert_eq!(parse(&render(&settings)), settings);
        }
        let text = render(&changed());
        assert_eq!(
            text,
            "# toastdeck settings\n\
             start_with_windows=true\n\
             high_priority=true\n\
             card_duration=1m\n\
             sound=false\n\
             corner=top-left\n\
             tone=capella\n\
             theme=dark\n"
        );
    }

    #[test]
    fn parse_ignores_unknown_keys_and_bad_values() {
        let text = "colour=red\n\
                    sound\n\
                    high_priority=maybe\n\
                    card_duration=2m\n\
                    corner=middle\n\
                    start_with_windows=true\n";
        let expected = Settings {
            start_with_windows: true,
            ..Settings::default()
        };
        assert_eq!(parse(text), expected);
    }

    #[test]
    fn parse_trims_and_skips_comments_and_blank_lines() {
        let text = "# a comment\n\
                    \n\
                    \x20  sound = false  \n\
                    \x20 card_duration =  5m \n\
                    corner= Top-Left\n\
                    \n";
        let expected = Settings {
            sound: false,
            card_duration: CardDuration::Minutes5,
            corner: Corner::TopLeft,
            ..Settings::default()
        };
        assert_eq!(parse(text), expected);
    }

    #[test]
    fn parse_later_duplicate_wins() {
        let text = "sound=false\nsound=true\ncorner=top-left\ncorner=bottom-left\n";
        let expected = Settings {
            corner: Corner::BottomLeft,
            ..Settings::default()
        };
        assert_eq!(parse(text), expected);
    }

    #[test]
    fn duration_names_round_trip() {
        let names: Vec<&str> = CardDuration::ALL.iter().map(|d| d.name()).collect();
        assert_eq!(names, ["10s", "30s", "1m", "5m", "never"]);
        for duration in CardDuration::ALL {
            assert_eq!(CardDuration::parse(duration.name()), Some(duration));
        }
        assert_eq!(CardDuration::parse("Never"), None);
        assert_eq!(CardDuration::parse("1 minute"), None);
        assert_eq!(CardDuration::parse(""), None);
        let labels: Vec<&str> = CardDuration::ALL.iter().map(|d| d.label()).collect();
        assert_eq!(
            labels,
            [
                "10 seconds",
                "30 seconds",
                "1 minute",
                "5 minutes",
                "Until dismissed"
            ]
        );
    }

    #[test]
    fn duration_limits() {
        assert_eq!(
            CardDuration::Seconds10.limit(),
            Some(Duration::from_secs(10))
        );
        assert_eq!(
            CardDuration::Seconds30.limit(),
            Some(Duration::from_secs(30))
        );
        assert_eq!(CardDuration::Minute.limit(), Some(Duration::from_secs(60)));
        assert_eq!(
            CardDuration::Minutes5.limit(),
            Some(Duration::from_secs(300))
        );
        assert_eq!(CardDuration::UntilDismissed.limit(), None);
    }

    #[test]
    fn dir_from_prefers_the_variable() {
        let dir = dir_from(
            Some(OsString::from("custom-dir")),
            Some(OsString::from("appdata")),
        );
        assert_eq!(dir, Some(PathBuf::from("custom-dir")));
        let empty = dir_from(Some(OsString::new()), Some(OsString::from("appdata")));
        assert_eq!(empty, Some(PathBuf::from("appdata").join(FOLDER_NAME)));
    }

    #[test]
    fn dir_from_uses_appdata_folder() {
        let dir = dir_from(None, Some(OsString::from("appdata")));
        assert_eq!(dir, Some(PathBuf::from("appdata").join(FOLDER_NAME)));
    }

    #[test]
    fn dir_from_with_nothing_is_none() {
        assert_eq!(dir_from(None, None), None);
        assert_eq!(dir_from(Some(OsString::new()), None), None);
        assert_eq!(dir_from(None, Some(OsString::new())), None);
    }

    #[test]
    fn save_then_load_round_trips_in_a_folder() {
        let scratch = Scratch::new("save_then_load_round_trips_in_a_folder");
        let dir = scratch.0.join("nested");
        save_to(&dir, &changed()).expect("save should succeed");
        assert_eq!(load_from(&dir), changed());
        assert!(dir.join(SETTINGS_FILE).is_file());
        assert!(!dir.join("settings.txt.tmp").exists());
    }

    #[test]
    fn load_from_missing_file_gives_defaults() {
        let scratch = Scratch::new("load_from_missing_file_gives_defaults");
        assert_eq!(load_from(&scratch.0), Settings::default());
    }

    #[test]
    fn parse_skips_a_byte_order_mark() {
        assert!(!parse("\u{feff}sound=false\n").sound);
    }

    #[test]
    fn load_from_reads_only_the_start_of_a_huge_file() {
        let scratch = Scratch::new("load_from_reads_only_the_start_of_a_huge_file");
        fs::create_dir_all(&scratch.0).expect("create scratch folder");
        let filler = "#".repeat(MAX_FILE_BYTES as usize);
        let text = format!("sound=false\n{filler}\ncorner=top-left\n");
        fs::write(scratch.0.join(SETTINGS_FILE), text).expect("write huge settings");
        let expected = Settings {
            sound: false,
            ..Settings::default()
        };
        assert_eq!(load_from(&scratch.0), expected);
    }

    #[test]
    fn save_replaces_an_existing_file() {
        let scratch = Scratch::new("save_replaces_an_existing_file");
        fs::create_dir_all(&scratch.0).expect("create scratch folder");
        fs::write(
            scratch.0.join(SETTINGS_FILE),
            "sound=false\ncorner=top-right\n",
        )
        .expect("write old settings");
        save_to(&scratch.0, &changed()).expect("save should succeed");
        assert_eq!(load_from(&scratch.0), changed());
    }
}
