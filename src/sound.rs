//! The notification tones: their names, labels, embedded WAV data and asynchronous playback.

use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

/// One of the eight notification tones bundled with toastdeck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tone {
    /// The `acrux` tone.
    Acrux,
    /// The `adara` tone.
    Adara,
    /// The `altair` tone.
    Altair,
    /// The `alya` tone.
    Alya,
    /// The `antares` tone.
    Antares,
    /// The `argon` tone, used when no other tone is chosen.
    #[default]
    Argon,
    /// The `capella` tone.
    Capella,
    /// The `vega` tone.
    Vega,
}

impl Tone {
    /// Every tone, in the order used by menus and settings.
    pub const ALL: [Tone; 8] = [
        Tone::Acrux,
        Tone::Adara,
        Tone::Altair,
        Tone::Alya,
        Tone::Antares,
        Tone::Argon,
        Tone::Capella,
        Tone::Vega,
    ];

    /// Returns the lowercase name of the tone, as stored in settings.
    pub fn name(self) -> &'static str {
        match self {
            Tone::Acrux => "acrux",
            Tone::Adara => "adara",
            Tone::Altair => "altair",
            Tone::Alya => "alya",
            Tone::Antares => "antares",
            Tone::Argon => "argon",
            Tone::Capella => "capella",
            Tone::Vega => "vega",
        }
    }

    /// Parses a tone name, ignoring ASCII case. Returns `None` for any other text.
    pub fn parse(text: &str) -> Option<Tone> {
        Tone::ALL
            .into_iter()
            .find(|tone| tone.name().eq_ignore_ascii_case(text))
    }

    /// Returns the capitalised label of the tone, as shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            Tone::Acrux => "Acrux",
            Tone::Adara => "Adara",
            Tone::Altair => "Altair",
            Tone::Alya => "Alya",
            Tone::Antares => "Antares",
            Tone::Argon => "Argon",
            Tone::Capella => "Capella",
            Tone::Vega => "Vega",
        }
    }

    /// Returns the bytes of the tone's WAV file, embedded in the program.
    pub fn bytes(self) -> &'static [u8] {
        match self {
            Tone::Acrux => include_bytes!("../assets/sounds/wav/aosp-acrux.wav"),
            Tone::Adara => include_bytes!("../assets/sounds/wav/aosp-adara.wav"),
            Tone::Altair => include_bytes!("../assets/sounds/wav/aosp-altair.wav"),
            Tone::Alya => include_bytes!("../assets/sounds/wav/aosp-alya.wav"),
            Tone::Antares => include_bytes!("../assets/sounds/wav/aosp-antares.wav"),
            Tone::Argon => include_bytes!("../assets/sounds/wav/aosp-argon.wav"),
            Tone::Capella => include_bytes!("../assets/sounds/wav/aosp-capella.wav"),
            Tone::Vega => include_bytes!("../assets/sounds/wav/aosp-vega.wav"),
        }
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
        let expected = [
            "acrux", "adara", "altair", "alya", "antares", "argon", "capella", "vega",
        ];
        for (tone, name) in Tone::ALL.iter().zip(expected) {
            assert_eq!(tone.name(), name);
            assert_eq!(Tone::parse(name), Some(*tone));
            assert_eq!(Tone::parse(&name.to_uppercase()), Some(*tone));
        }
        assert_eq!(Tone::parse("Argon "), None);
        assert_eq!(Tone::parse("bell"), None);
        assert_eq!(Tone::parse(""), None);
    }

    #[test]
    fn labels_are_capitalised_names() {
        for tone in Tone::ALL {
            let name = tone.name();
            let mut chars = name.chars();
            let first = chars.next().map(|c| c.to_ascii_uppercase());
            let label: String = first.into_iter().chain(chars).collect();
            assert_eq!(tone.label(), label);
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
