//! The tray menu model: which items exist, which are enabled, what each command is, and the tooltip text.
//!
//! Nothing here calls the Windows API, so every rule can be tested on any machine.

use crate::model::CaptureAccess;
use crate::overlay::layout::Corner;
use crate::settings::{CardDuration, Settings};
use crate::sound::Tone;
use crate::theme::ThemeChoice;

/// Identifier of the `Retry notification access` menu item.
pub const ID_RETRY: u32 = 1001;
/// Identifier of the `Clear all` menu item.
pub const ID_CLEAR_ALL: u32 = 1002;
/// Identifier of the `Quit` menu item.
pub const ID_QUIT: u32 = 1003;
/// Identifier of the `Send test notification` menu item.
pub const ID_TEST: u32 = 1007;
/// Identifier of the `Start with Windows` check item.
pub const ID_START_WITH_WINDOWS: u32 = 1004;
/// Identifier of the `High priority` check item.
pub const ID_HIGH_PRIORITY: u32 = 1005;
/// Identifier of the `Play sound` check item.
pub const ID_SOUND: u32 = 1006;
/// Identifier of the first card duration choice; the choice with index `i` in [`CardDuration::ALL`] is `ID_DURATION_BASE + i`.
pub const ID_DURATION_BASE: u32 = 1100;
/// Identifier of the first screen corner choice; the choice with index `i` in [`Corner::ALL`] is `ID_CORNER_BASE + i`.
pub const ID_CORNER_BASE: u32 = 1200;
/// Identifier of the first sound tone choice; the choice with index `i` in [`Tone::ALL`] is `ID_TONE_BASE + i`.
pub const ID_TONE_BASE: u32 = 1300;
/// Identifier of the first theme choice; the choice with index `i` in [`ThemeChoice::ALL`] is `ID_THEME_BASE + i`.
pub const ID_THEME_BASE: u32 = 1400;

/// Longest tooltip Windows accepts, in UTF-16 units.
pub const TOOLTIP_LIMIT: usize = 127;

/// A command the tray can run, independent of the menu id it arrived with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    /// Ask Windows for notification access again.
    RetryAccess,
    /// Remove every card from the deck.
    ClearAll,
    /// Show a test notification from the tray icon.
    SendTest,
    /// End the application.
    Quit,
    /// Turn the start-with-Windows setting on or off.
    ToggleStartWithWindows,
    /// Turn the high-priority setting on or off.
    ToggleHighPriority,
    /// Turn the sound setting on or off.
    ToggleSound,
    /// Choose how long a card stays.
    SetDuration(CardDuration),
    /// Choose the screen corner the overlay sits in.
    SetCorner(Corner),
    /// Choose the sound tone; the tone is previewed as well.
    SetTone(Tone),
    /// Choose the colour theme of the overlay.
    SetTheme(ThemeChoice),
}

/// Maps a menu identifier to its command; `None` for any identifier this menu does not own.
pub fn command_for_id(id: u32) -> Option<TrayCommand> {
    match id {
        ID_RETRY => Some(TrayCommand::RetryAccess),
        ID_CLEAR_ALL => Some(TrayCommand::ClearAll),
        ID_TEST => Some(TrayCommand::SendTest),
        ID_QUIT => Some(TrayCommand::Quit),
        ID_START_WITH_WINDOWS => Some(TrayCommand::ToggleStartWithWindows),
        ID_HIGH_PRIORITY => Some(TrayCommand::ToggleHighPriority),
        ID_SOUND => Some(TrayCommand::ToggleSound),
        _ => duration_for_id(id)
            .map(TrayCommand::SetDuration)
            .or_else(|| corner_for_id(id).map(TrayCommand::SetCorner))
            .or_else(|| tone_for_id(id).map(TrayCommand::SetTone))
            .or_else(|| theme_for_id(id).map(TrayCommand::SetTheme)),
    }
}

/// The colour theme whose radio item has identifier `id`, if any.
fn theme_for_id(id: u32) -> Option<ThemeChoice> {
    let index = id.checked_sub(ID_THEME_BASE)?;
    ThemeChoice::ALL.get(index as usize).copied()
}

/// The sound tone whose radio item has identifier `id`, if any.
fn tone_for_id(id: u32) -> Option<Tone> {
    let index = id.checked_sub(ID_TONE_BASE)?;
    Tone::ALL.get(index as usize).copied()
}

/// The card duration whose radio item has identifier `id`, if any.
fn duration_for_id(id: u32) -> Option<CardDuration> {
    let index = id.checked_sub(ID_DURATION_BASE)?;
    CardDuration::ALL.get(index as usize).copied()
}

/// The screen corner whose radio item has identifier `id`, if any.
fn corner_for_id(id: u32) -> Option<Corner> {
    let index = id.checked_sub(ID_CORNER_BASE)?;
    Corner::ALL.get(index as usize).copied()
}

/// Returns the menu identifier of `command`.
pub fn id_for_command(command: TrayCommand) -> u32 {
    match command {
        TrayCommand::RetryAccess => ID_RETRY,
        TrayCommand::ClearAll => ID_CLEAR_ALL,
        TrayCommand::SendTest => ID_TEST,
        TrayCommand::Quit => ID_QUIT,
        TrayCommand::ToggleStartWithWindows => ID_START_WITH_WINDOWS,
        TrayCommand::ToggleHighPriority => ID_HIGH_PRIORITY,
        TrayCommand::ToggleSound => ID_SOUND,
        TrayCommand::SetDuration(duration) => {
            let index = CardDuration::ALL
                .iter()
                .position(|candidate| *candidate == duration)
                .unwrap_or(0);
            ID_DURATION_BASE + index as u32
        }
        TrayCommand::SetCorner(corner) => {
            let index = Corner::ALL
                .iter()
                .position(|candidate| *candidate == corner)
                .unwrap_or(0);
            ID_CORNER_BASE + index as u32
        }
        TrayCommand::SetTone(tone) => {
            let index = Tone::ALL
                .iter()
                .position(|candidate| *candidate == tone)
                .unwrap_or(0);
            ID_TONE_BASE + index as u32
        }
        TrayCommand::SetTheme(theme) => {
            let index = ThemeChoice::ALL
                .iter()
                .position(|candidate| *candidate == theme)
                .unwrap_or(0);
            ID_THEME_BASE + index as u32
        }
    }
}

/// What the menu needs to know when it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuState {
    /// Current capture access reported by Windows.
    pub access: CaptureAccess,
    /// Number of cards on the deck.
    pub cards: usize,
    /// The settings the check items and radio choices show.
    pub settings: Settings,
}

/// One entry of the tray menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuItem {
    /// A clickable item that runs `id`.
    Command {
        /// Menu identifier sent back as `WM_COMMAND`.
        id: u32,
        /// Text shown to the user.
        label: &'static str,
        /// Whether the item can be chosen.
        enabled: bool,
    },
    /// A clickable item with a check mark when `checked`; greyed out when not `enabled`.
    Check {
        /// Menu identifier sent back as `WM_COMMAND`.
        id: u32,
        /// Text shown to the user.
        label: &'static str,
        /// Whether the check mark is shown.
        checked: bool,
        /// Whether the item can be chosen.
        enabled: bool,
    },
    /// A clickable choice that is marked when `selected`.
    Radio {
        /// Menu identifier sent back as `WM_COMMAND`.
        id: u32,
        /// Text shown to the user.
        label: &'static str,
        /// Whether this is the current choice.
        selected: bool,
    },
    /// A menu that holds other items.
    Submenu {
        /// Text shown to the user.
        label: &'static str,
        /// The items of the submenu, in display order.
        items: Vec<MenuItem>,
    },
    /// A horizontal line between groups of items.
    Separator,
    /// Starts a new column; the item after it is placed at the top of that column.
    ColumnBreak,
    /// A line of text that cannot be chosen.
    Info {
        /// Text shown to the user.
        label: &'static str,
    },
}

/// Returns the menu items for `state`, in display order.
pub fn menu_items(state: MenuState) -> Vec<MenuItem> {
    vec![
        MenuItem::Command {
            id: ID_RETRY,
            label: "Retry notification access",
            enabled: state.access != CaptureAccess::Allowed,
        },
        MenuItem::Command {
            id: ID_CLEAR_ALL,
            label: "Clear all",
            enabled: state.cards > 0,
        },
        MenuItem::Command {
            id: ID_TEST,
            label: "Send test notification",
            enabled: true,
        },
        MenuItem::Submenu {
            label: "Settings",
            items: settings_items(&state.settings),
        },
        MenuItem::Submenu {
            label: "About",
            items: about_items(),
        },
        MenuItem::Separator,
        MenuItem::Command {
            id: ID_QUIT,
            label: "Quit",
            enabled: true,
        },
    ]
}

/// The lines of the `About` submenu: the version, the sound credit and the licence.
fn about_items() -> Vec<MenuItem> {
    vec![
        MenuItem::Info {
            label: concat!("toastdeck ", env!("CARGO_PKG_VERSION")),
        },
        MenuItem::Info {
            label: "Sounds: Android Open Source Project",
        },
        MenuItem::Info {
            label: "MIT License",
        },
    ]
}

/// Whether high priority is in effect: it only applies together with start with Windows.
pub fn high_priority_in_effect(settings: &Settings) -> bool {
    settings.start_with_windows && settings.high_priority
}

/// The items of the `Settings` submenu: two check items, a separator, the sound items, a separator
/// and three radio submenus.
///
/// High priority is only in effect with start with Windows, so it is greyed out and unchecked while
/// start with Windows is off.
fn settings_items(settings: &Settings) -> Vec<MenuItem> {
    vec![
        MenuItem::Check {
            id: ID_START_WITH_WINDOWS,
            label: "Start with Windows",
            checked: settings.start_with_windows,
            enabled: true,
        },
        MenuItem::Check {
            id: ID_HIGH_PRIORITY,
            label: "High priority",
            checked: high_priority_in_effect(settings),
            enabled: settings.start_with_windows,
        },
        MenuItem::Separator,
        MenuItem::Check {
            id: ID_SOUND,
            label: "Play sound",
            checked: settings.sound,
            enabled: true,
        },
        MenuItem::Submenu {
            label: "Sound tone",
            items: tone_items(settings.tone),
        },
        MenuItem::Separator,
        MenuItem::Submenu {
            label: "Card duration",
            items: duration_items(settings.card_duration),
        },
        MenuItem::Submenu {
            label: "Screen corner",
            items: corner_items(settings.corner),
        },
        MenuItem::Submenu {
            label: "Theme",
            items: theme_items(settings.theme),
        },
    ]
}

/// One radio item per colour theme, in [`ThemeChoice::ALL`] order; `current` is selected.
fn theme_items(current: ThemeChoice) -> Vec<MenuItem> {
    ThemeChoice::ALL
        .iter()
        .enumerate()
        .map(|(index, theme)| MenuItem::Radio {
            id: ID_THEME_BASE + index as u32,
            label: theme.label(),
            selected: *theme == current,
        })
        .collect()
}

/// One radio item per card duration, in [`CardDuration::ALL`] order; `current` is selected.
fn duration_items(current: CardDuration) -> Vec<MenuItem> {
    CardDuration::ALL
        .iter()
        .enumerate()
        .map(|(index, duration)| MenuItem::Radio {
            id: ID_DURATION_BASE + index as u32,
            label: duration.label(),
            selected: *duration == current,
        })
        .collect()
}

/// One radio item per screen corner, in [`Corner::ALL`] order; `current` is selected.
fn corner_items(current: Corner) -> Vec<MenuItem> {
    Corner::ALL
        .iter()
        .enumerate()
        .map(|(index, corner)| MenuItem::Radio {
            id: ID_CORNER_BASE + index as u32,
            label: corner_label(*corner),
            selected: *corner == current,
        })
        .collect()
}

/// Number of tones in each column of the tone list; a column break comes before the tones at
/// indexes 18 and 36.
const TONE_COLUMN_START: usize = 18;

/// One radio item per sound tone, in [`Tone::ALL`] order; `current` is selected. Column breaks
/// split the list into columns as described at [`TONE_COLUMN_START`].
fn tone_items(current: Tone) -> Vec<MenuItem> {
    let mut items = Vec::with_capacity(Tone::ALL.len() + 2);
    for (index, tone) in Tone::ALL.iter().enumerate() {
        if index == TONE_COLUMN_START || index == 2 * TONE_COLUMN_START {
            items.push(MenuItem::ColumnBreak);
        }
        items.push(MenuItem::Radio {
            id: ID_TONE_BASE + index as u32,
            label: tone.label(),
            selected: *tone == current,
        });
    }
    items
}

/// The text of a screen corner in the tray menu.
fn corner_label(corner: Corner) -> &'static str {
    match corner {
        Corner::TopLeft => "Top left",
        Corner::TopRight => "Top right",
        Corner::BottomLeft => "Bottom left",
        Corner::BottomRight => "Bottom right",
    }
}

/// Returns the tooltip for a deck holding `cards` cards, never longer than [`TOOLTIP_LIMIT`] UTF-16 units.
pub fn tooltip(cards: usize) -> String {
    let text = match cards {
        0 => "toastdeck".to_string(),
        1 => "toastdeck - 1 notification".to_string(),
        many => format!("toastdeck - {many} notifications"),
    };
    truncate_utf16(&text, TOOLTIP_LIMIT)
}

/// Cuts `text` to at most `limit` UTF-16 units without splitting a character.
fn truncate_utf16(text: &str, limit: usize) -> String {
    let mut units = 0;
    let mut out = String::new();
    for ch in text.chars() {
        let width = ch.len_utf16();
        if units + width > limit {
            break;
        }
        units += width;
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(access: CaptureAccess, cards: usize) -> MenuState {
        MenuState {
            access,
            cards,
            settings: Settings::default(),
        }
    }

    fn with_settings(settings: Settings) -> MenuState {
        MenuState {
            access: CaptureAccess::Allowed,
            cards: 1,
            settings,
        }
    }

    fn command(items: &[MenuItem], id: u32) -> (&'static str, bool) {
        items
            .iter()
            .find_map(|item| match item {
                MenuItem::Command {
                    id: item_id,
                    label,
                    enabled,
                } if *item_id == id => Some((*label, *enabled)),
                _ => None,
            })
            .expect("menu has the command")
    }

    /// The items of the submenu called `label`, found at the top level of `items`.
    fn submenu<'a>(items: &'a [MenuItem], label: &str) -> &'a [MenuItem] {
        items
            .iter()
            .find_map(|item| match item {
                MenuItem::Submenu {
                    label: item_label,
                    items,
                } if *item_label == label => Some(items.as_slice()),
                _ => None,
            })
            .expect("menu has the submenu")
    }

    /// Collects the identifiers of every item in `items`, nested submenus included.
    fn collect_ids(items: &[MenuItem], out: &mut Vec<u32>) {
        for item in items {
            match item {
                MenuItem::Command { id, .. }
                | MenuItem::Check { id, .. }
                | MenuItem::Radio { id, .. } => out.push(*id),
                MenuItem::Submenu { items, .. } => collect_ids(items, out),
                MenuItem::Separator | MenuItem::ColumnBreak | MenuItem::Info { .. } => {}
            }
        }
    }

    #[test]
    fn retry_is_enabled_unless_access_is_allowed() {
        let allowed = menu_items(state(CaptureAccess::Allowed, 0));
        assert_eq!(
            command(&allowed, ID_RETRY),
            ("Retry notification access", false)
        );

        for access in [
            CaptureAccess::Disabled,
            CaptureAccess::Denied,
            CaptureAccess::Unspecified,
        ] {
            let items = menu_items(state(access, 0));
            assert!(command(&items, ID_RETRY).1, "retry enabled for {access:?}");
        }
    }

    #[test]
    fn clear_all_is_enabled_only_with_cards() {
        let empty = menu_items(state(CaptureAccess::Allowed, 0));
        assert_eq!(command(&empty, ID_CLEAR_ALL), ("Clear all", false));

        let one = menu_items(state(CaptureAccess::Allowed, 1));
        assert_eq!(command(&one, ID_CLEAR_ALL), ("Clear all", true));
    }

    #[test]
    fn quit_is_always_enabled() {
        for cards in [0, 3] {
            for access in [CaptureAccess::Allowed, CaptureAccess::Denied] {
                let items = menu_items(state(access, cards));
                assert_eq!(command(&items, ID_QUIT), ("Quit", true));
            }
        }
    }

    #[test]
    fn separator_comes_before_quit() {
        let items = menu_items(state(CaptureAccess::Allowed, 2));
        assert_eq!(items.len(), 7);
        assert_eq!(
            items[0],
            MenuItem::Command {
                id: ID_RETRY,
                label: "Retry notification access",
                enabled: false,
            }
        );
        assert_eq!(command(&items, ID_CLEAR_ALL), ("Clear all", true));
        assert_eq!(command(&items, ID_TEST), ("Send test notification", true));
        assert!(matches!(
            items[3],
            MenuItem::Submenu {
                label: "Settings",
                ..
            }
        ));
        assert!(matches!(items[4], MenuItem::Submenu { label: "About", .. }));
        assert_eq!(items[5], MenuItem::Separator);
        assert_eq!(command(&items, ID_QUIT), ("Quit", true));
        assert!(matches!(items[6], MenuItem::Command { id: ID_QUIT, .. }));
    }

    #[test]
    fn about_shows_the_version_and_credits() {
        let items = menu_items(state(CaptureAccess::Allowed, 0));
        let about = submenu(&items, "About");
        assert_eq!(
            about,
            [
                MenuItem::Info {
                    label: concat!("toastdeck ", env!("CARGO_PKG_VERSION")),
                },
                MenuItem::Info {
                    label: "Sounds: Android Open Source Project",
                },
                MenuItem::Info {
                    label: "MIT License",
                },
            ]
        );
        assert_eq!(
            about[0],
            MenuItem::Info {
                label: concat!("toastdeck ", env!("CARGO_PKG_VERSION")),
            }
        );
    }

    #[test]
    fn high_priority_is_greyed_and_unchecked_without_start_with_windows() {
        let settings = Settings {
            start_with_windows: false,
            high_priority: true,
            ..Settings::default()
        };
        let items = menu_items(with_settings(settings));
        let entries = submenu(&items, "Settings");
        assert_eq!(
            entries[1],
            MenuItem::Check {
                id: ID_HIGH_PRIORITY,
                label: "High priority",
                checked: false,
                enabled: false,
            }
        );
    }

    #[test]
    fn high_priority_is_enabled_and_checked_with_start_with_windows() {
        let settings = Settings {
            start_with_windows: true,
            high_priority: true,
            ..Settings::default()
        };
        let items = menu_items(with_settings(settings));
        let entries = submenu(&items, "Settings");
        assert_eq!(
            entries[1],
            MenuItem::Check {
                id: ID_HIGH_PRIORITY,
                label: "High priority",
                checked: true,
                enabled: true,
            }
        );
    }

    #[test]
    fn column_breaks_split_the_tone_list() {
        let items = menu_items(with_settings(Settings::default()));
        let tones = submenu(submenu(&items, "Settings"), "Sound tone");
        let breaks: Vec<usize> = tones
            .iter()
            .enumerate()
            .filter(|(_, item)| **item == MenuItem::ColumnBreak)
            .map(|(index, _)| index)
            .collect();
        // Each break sits in front of the radio at index 18 and index 36 of the tone list.
        assert_eq!(breaks, [18, 37]);
        assert_eq!(tones.len(), Tone::ALL.len() + 2);
        assert!(matches!(
            tones[19],
            MenuItem::Radio { id, .. } if id == ID_TONE_BASE + 18
        ));
        assert!(matches!(
            tones[38],
            MenuItem::Radio { id, .. } if id == ID_TONE_BASE + 36
        ));
    }

    #[test]
    fn settings_submenu_follows_the_settings() {
        let settings = Settings {
            start_with_windows: true,
            high_priority: false,
            sound: false,
            ..Settings::default()
        };
        let items = menu_items(with_settings(settings));
        let entries = submenu(&items, "Settings");
        assert_eq!(entries.len(), 9);
        assert_eq!(
            entries[0],
            MenuItem::Check {
                id: ID_START_WITH_WINDOWS,
                label: "Start with Windows",
                checked: true,
                enabled: true,
            }
        );
        assert_eq!(
            entries[1],
            MenuItem::Check {
                id: ID_HIGH_PRIORITY,
                label: "High priority",
                checked: false,
                enabled: true,
            }
        );
        assert_eq!(entries[2], MenuItem::Separator);
        assert_eq!(
            entries[3],
            MenuItem::Check {
                id: ID_SOUND,
                label: "Play sound",
                checked: false,
                enabled: true,
            }
        );
        assert!(matches!(
            entries[4],
            MenuItem::Submenu {
                label: "Sound tone",
                ..
            }
        ));
        assert_eq!(entries[5], MenuItem::Separator);
        assert!(matches!(
            entries[6],
            MenuItem::Submenu {
                label: "Card duration",
                ..
            }
        ));
        assert!(matches!(
            entries[7],
            MenuItem::Submenu {
                label: "Screen corner",
                ..
            }
        ));
        assert!(matches!(
            entries[8],
            MenuItem::Submenu { label: "Theme", .. }
        ));
    }

    #[test]
    fn theme_radio_marks_only_the_current_choice() {
        for current in ThemeChoice::ALL {
            let settings = Settings {
                theme: current,
                ..Settings::default()
            };
            let items = menu_items(with_settings(settings));
            let themes = submenu(submenu(&items, "Settings"), "Theme");
            let labels: Vec<&str> = themes
                .iter()
                .filter_map(|item| match item {
                    MenuItem::Radio { label, .. } => Some(*label),
                    _ => None,
                })
                .collect();
            assert_eq!(labels, ["System", "Light", "Dark"]);
            let selected: Vec<&str> = themes
                .iter()
                .filter_map(|item| match item {
                    MenuItem::Radio {
                        label,
                        selected: true,
                        ..
                    } => Some(*label),
                    _ => None,
                })
                .collect();
            assert_eq!(selected, [current.label()], "current {current:?}");
        }
    }

    #[test]
    fn theme_ids_follow_list_order() {
        assert_eq!(ID_THEME_BASE, 1400);
        for (index, theme) in ThemeChoice::ALL.into_iter().enumerate() {
            let command = TrayCommand::SetTheme(theme);
            assert_eq!(id_for_command(command), ID_THEME_BASE + index as u32);
            assert_eq!(command_for_id(id_for_command(command)), Some(command));
        }
    }

    #[test]
    fn tone_radio_marks_only_the_current_tone() {
        for current in Tone::ALL {
            let settings = Settings {
                tone: current,
                ..Settings::default()
            };
            let items = menu_items(with_settings(settings));
            let tones = submenu(submenu(&items, "Settings"), "Sound tone");
            let labels: Vec<&str> = tones
                .iter()
                .filter_map(|item| match item {
                    MenuItem::Radio { label, .. } => Some(*label),
                    _ => None,
                })
                .collect();
            let expected: Vec<&str> = Tone::ALL.iter().map(|tone| tone.label()).collect();
            assert_eq!(labels, expected);
            let selected: Vec<&str> = tones
                .iter()
                .filter_map(|item| match item {
                    MenuItem::Radio {
                        label,
                        selected: true,
                        ..
                    } => Some(*label),
                    _ => None,
                })
                .collect();
            assert_eq!(selected, [current.label()], "current {current:?}");
        }
    }

    #[test]
    fn tone_ids_follow_list_order() {
        assert_eq!(ID_TONE_BASE, 1300);
        for (index, tone) in Tone::ALL.into_iter().enumerate() {
            let command = TrayCommand::SetTone(tone);
            assert_eq!(id_for_command(command), ID_TONE_BASE + index as u32);
            assert_eq!(command_for_id(id_for_command(command)), Some(command));
        }
    }

    #[test]
    fn duration_radio_marks_only_the_current_choice() {
        for current in CardDuration::ALL {
            let settings = Settings {
                card_duration: current,
                ..Settings::default()
            };
            let items = menu_items(with_settings(settings));
            let durations = submenu(submenu(&items, "Settings"), "Card duration");
            assert_eq!(durations.len(), 5);
            let labels: Vec<&str> = durations
                .iter()
                .filter_map(|item| match item {
                    MenuItem::Radio { label, .. } => Some(*label),
                    _ => None,
                })
                .collect();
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
            let selected: Vec<&str> = durations
                .iter()
                .filter_map(|item| match item {
                    MenuItem::Radio {
                        label,
                        selected: true,
                        ..
                    } => Some(*label),
                    _ => None,
                })
                .collect();
            assert_eq!(selected, [current.label()], "current {current:?}");
        }
    }

    #[test]
    fn corner_radio_marks_only_the_current_corner() {
        for current in Corner::ALL {
            let settings = Settings {
                corner: current,
                ..Settings::default()
            };
            let items = menu_items(with_settings(settings));
            let corners = submenu(submenu(&items, "Settings"), "Screen corner");
            let labels: Vec<&str> = corners
                .iter()
                .filter_map(|item| match item {
                    MenuItem::Radio { label, .. } => Some(*label),
                    _ => None,
                })
                .collect();
            assert_eq!(
                labels,
                ["Top left", "Top right", "Bottom left", "Bottom right"]
            );
            let selected: Vec<&str> = corners
                .iter()
                .filter_map(|item| match item {
                    MenuItem::Radio {
                        label,
                        selected: true,
                        ..
                    } => Some(*label),
                    _ => None,
                })
                .collect();
            assert_eq!(selected.len(), 1, "current {current:?}");
        }
    }

    #[test]
    fn ids_round_trip_through_commands() {
        for command in [
            TrayCommand::RetryAccess,
            TrayCommand::ClearAll,
            TrayCommand::SendTest,
            TrayCommand::Quit,
        ] {
            assert_eq!(command_for_id(id_for_command(command)), Some(command));
        }
    }

    #[test]
    fn setting_ids_round_trip_through_commands() {
        for (id, command) in [
            (ID_START_WITH_WINDOWS, TrayCommand::ToggleStartWithWindows),
            (ID_HIGH_PRIORITY, TrayCommand::ToggleHighPriority),
            (ID_SOUND, TrayCommand::ToggleSound),
        ] {
            assert_eq!(id_for_command(command), id);
            assert_eq!(command_for_id(id), Some(command));
        }
        for duration in CardDuration::ALL {
            let command = TrayCommand::SetDuration(duration);
            assert_eq!(command_for_id(id_for_command(command)), Some(command));
        }
        for corner in Corner::ALL {
            let command = TrayCommand::SetCorner(corner);
            assert_eq!(command_for_id(id_for_command(command)), Some(command));
        }
    }

    #[test]
    fn duration_and_corner_ids_follow_list_order() {
        assert_eq!(ID_DURATION_BASE, 1100);
        assert_eq!(ID_CORNER_BASE, 1200);
        for (index, duration) in CardDuration::ALL.into_iter().enumerate() {
            assert_eq!(
                id_for_command(TrayCommand::SetDuration(duration)),
                ID_DURATION_BASE + index as u32
            );
        }
        for (index, corner) in Corner::ALL.into_iter().enumerate() {
            assert_eq!(
                id_for_command(TrayCommand::SetCorner(corner)),
                ID_CORNER_BASE + index as u32
            );
        }
    }

    #[test]
    fn ids_are_unique() {
        let settings = Settings {
            start_with_windows: true,
            high_priority: true,
            sound: false,
            card_duration: CardDuration::Minute,
            corner: Corner::TopLeft,
            tone: Tone::Vega,
            theme: ThemeChoice::Light,
        };
        for menu in [state(CaptureAccess::Denied, 0), with_settings(settings)] {
            let mut ids = Vec::new();
            collect_ids(&menu_items(menu), &mut ids);
            // Retry, clear all, test, quit, three checks, five durations, four corners, 53 tones and three themes.
            assert_eq!(ids.len(), 72);
            let mut unique = ids.clone();
            unique.sort_unstable();
            unique.dedup();
            assert_eq!(unique.len(), ids.len(), "duplicate ids in {ids:?}");
            for id in ids {
                assert!(command_for_id(id).is_some(), "id {id} has a command");
            }
        }
    }

    #[test]
    fn unknown_id_is_not_a_command() {
        for id in [
            0,
            1000,
            1099,
            1105,
            1204,
            1300 + Tone::ALL.len() as u32,
            1403,
            u32::MAX,
        ] {
            assert_eq!(command_for_id(id), None, "id {id}");
        }
    }

    #[test]
    fn tooltip_for_zero_one_and_many() {
        assert_eq!(tooltip(0), "toastdeck");
        assert_eq!(tooltip(1), "toastdeck - 1 notification");
        assert_eq!(tooltip(5), "toastdeck - 5 notifications");
    }

    #[test]
    fn tooltip_fits_the_limit() {
        for cards in [0, 1, 99, 100_000, usize::MAX] {
            let text = tooltip(cards);
            assert!(
                text.encode_utf16().count() <= TOOLTIP_LIMIT,
                "tooltip for {cards} is too long: {text}"
            );
        }
    }
}
