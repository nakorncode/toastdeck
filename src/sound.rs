//! The notification tones: their names, labels, embedded WAV data and asynchronous playback.

use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

/// Declares [`Tone`] from `Variant => "name"` pairs: the variant is the label shown to the user,
/// the name is stored in settings and picks the embedded file.
macro_rules! tones {
    ($($variant:ident => $name:literal,)+) => {
        /// One of the notification tones bundled with toastdeck.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Tone {
            $(
                #[doc = concat!("The `", $name, "` tone.")]
                $variant,
            )+
        }

        impl Tone {
            /// Every tone, in the order used by menus and settings.
            pub const ALL: [Tone; [$($name),+].len()] = [$(Tone::$variant),+];

            /// Returns the lowercase name of the tone, as stored in settings.
            pub fn name(self) -> &'static str {
                match self {
                    $(Tone::$variant => $name,)+
                }
            }

            /// Returns the label of the tone, as shown to the user.
            pub fn label(self) -> &'static str {
                match self {
                    $(Tone::$variant => stringify!($variant),)+
                }
            }

            /// Returns the bytes of the tone's WAV file, embedded in the program.
            pub fn bytes(self) -> &'static [u8] {
                match self {
                    $(Tone::$variant => {
                        include_bytes!(concat!("../assets/sounds/wav/aosp-", $name, ".wav"))
                    })+
                }
            }
        }
    };
}

tones! {
    Acrux => "acrux",
    Adara => "adara",
    Altair => "altair",
    Alya => "alya",
    Antimony => "antimony",
    Arcturus => "arcturus",
    Argon => "argon",
    Ariel => "ariel",
    Bellatrix => "bellatrix",
    Beryllium => "beryllium",
    Capella => "capella",
    Carme => "carme",
    Ceres => "ceres",
    CetiAlpha => "cetialpha",
    Cobalt => "cobalt",
    Deneb => "deneb",
    Elara => "elara",
    Europa => "europa",
    Fluorine => "fluorine",
    Gallium => "gallium",
    Helium => "helium",
    Hojus => "hojus",
    Iapetus => "iapetus",
    Io => "io",
    Iridium => "iridium",
    Krypton => "krypton",
    Mira => "mira",
    Palladium => "palladium",
    Polaris => "polaris",
    Pollux => "pollux",
    Procyon => "procyon",
    Proxima => "proxima",
    Radon => "radon",
    Rhea => "rhea",
    Rubidium => "rubidium",
    Salacia => "salacia",
    Selenium => "selenium",
    Spica => "spica",
    Strontium => "strontium",
    Syrma => "syrma",
    Talitha => "talitha",
    Tethys => "tethys",
    Thallium => "thallium",
    Titan => "titan",
    Upsilon => "upsilon",
    Vega => "vega",
    Xenon => "xenon",
    Zirconium => "zirconium",
}

impl Default for Tone {
    /// Argon is used when no other tone is chosen.
    fn default() -> Tone {
        Tone::Argon
    }
}

/// Names that Android ships with the same audio as another tone, each with the tone kept for it.
/// A setting saved with such a name still gets the same sound.
const SAME_AUDIO: [(&str, Tone); 5] = [
    ("antares", Tone::Acrux),
    ("betelgeuse", Tone::Bellatrix),
    ("lalande", Tone::Cobalt),
    ("shaula", Tone::Io),
    ("tejat", Tone::Deneb),
];

impl Tone {
    /// Parses a tone name or a name in [`SAME_AUDIO`], ignoring ASCII case. Returns `None` for any
    /// other text.
    pub fn parse(text: &str) -> Option<Tone> {
        if let Some((_, tone)) = SAME_AUDIO
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(text))
        {
            return Some(*tone);
        }
        Tone::ALL
            .into_iter()
            .find(|tone| tone.name().eq_ignore_ascii_case(text))
    }
}

/// Plays `tone` asynchronously and ignores the result.
pub fn play(tone: Tone) {
    let _ = try_play(tone);
}

/// Starts playing `tone` asynchronously and returns whether the system reported success.
pub fn try_play(tone: Tone) -> bool {
    let data = tone.bytes();
    // SAFETY: `data` is a `'static` slice, so the memory outlives the asynchronous
    // playback that `SND_ASYNC` starts; `SND_MEMORY` makes the API read it as a WAV image.
    // The pointer is only passed on, never dereferenced as `u16`, so the byte alignment of
    // `include_bytes!` data does not matter.
    let started = unsafe {
        PlaySoundW(
            PCWSTR(data.as_ptr().cast::<u16>()),
            None,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        )
    };
    started.as_bool()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the `(id, body)` pairs of the RIFF chunks in `wav`, starting after the header.
    fn chunks(wav: &[u8]) -> Vec<(&[u8], &[u8])> {
        let mut found = Vec::new();
        let mut pos = 12;
        while pos + 8 <= wav.len() {
            let id = &wav[pos..pos + 4];
            let size = u32::from_le_bytes([wav[pos + 4], wav[pos + 5], wav[pos + 6], wav[pos + 7]]);
            let start = pos + 8;
            let end = (start + size as usize).min(wav.len());
            found.push((id, &wav[start..end]));
            pos = start + size as usize + (size as usize & 1);
        }
        found
    }

    #[test]
    fn names_round_trip_through_parse() {
        for tone in Tone::ALL {
            let name = tone.name();
            assert_eq!(Tone::parse(name), Some(tone));
            assert_eq!(Tone::parse(&name.to_uppercase()), Some(tone));
        }
        assert_eq!(Tone::parse("Argon "), None);
        assert_eq!(Tone::parse("bell"), None);
        assert_eq!(Tone::parse(""), None);
    }

    #[test]
    fn all_tones_are_listed_alphabetically() {
        assert_eq!(Tone::ALL.len(), 48);
        assert!(Tone::ALL.windows(2).all(|p| p[0].name() < p[1].name()));
    }

    #[test]
    fn a_dropped_name_gives_the_tone_with_the_same_audio() {
        for (name, tone) in SAME_AUDIO {
            assert_eq!(Tone::parse(name), Some(tone));
            assert!(Tone::ALL.iter().all(|kept| kept.name() != name));
        }
    }

    #[test]
    fn no_two_tones_share_audio() {
        for (index, tone) in Tone::ALL.iter().enumerate() {
            for other in &Tone::ALL[index + 1..] {
                assert!(
                    tone.bytes() != other.bytes(),
                    "{} and {} are the same sound",
                    tone.name(),
                    other.name()
                );
            }
        }
    }

    #[test]
    fn labels_are_the_names_with_capitals() {
        for tone in Tone::ALL {
            assert!(tone.label().starts_with(|c: char| c.is_ascii_uppercase()));
            assert!(tone.label().eq_ignore_ascii_case(tone.name()));
        }
    }

    #[test]
    fn default_tone_is_argon() {
        assert_eq!(Tone::default(), Tone::Argon);
    }

    #[test]
    fn every_tone_is_a_pcm_wav() {
        for tone in Tone::ALL {
            let wav = tone.bytes();
            let name = tone.name();
            assert!(wav.len() > 12, "{name}: file too short");
            assert_eq!(&wav[0..4], b"RIFF", "{name}: missing RIFF");
            assert_eq!(&wav[8..12], b"WAVE", "{name}: missing WAVE");

            let found = chunks(wav);
            let fmt = found
                .iter()
                .find(|(id, _)| *id == b"fmt ")
                .unwrap_or_else(|| panic!("{name}: no fmt chunk"));
            let body = fmt.1;
            assert!(body.len() >= 16, "{name}: fmt chunk too short");
            let format_tag = u16::from_le_bytes([body[0], body[1]]);
            let channels = u16::from_le_bytes([body[2], body[3]]);
            let bits = u16::from_le_bytes([body[14], body[15]]);
            assert_eq!(format_tag, 1, "{name}: not PCM");
            assert_eq!(channels, 1, "{name}: not mono");
            assert_eq!(bits, 16, "{name}: not 16-bit");

            let data = found
                .iter()
                .find(|(id, _)| *id == b"data")
                .unwrap_or_else(|| panic!("{name}: no data chunk"));
            assert!(!data.1.is_empty(), "{name}: empty data chunk");
        }
    }

    #[test]
    #[ignore = "needs an audio session"]
    fn playing_a_tone_reports_success() {
        assert!(try_play(Tone::Argon));
    }
}
