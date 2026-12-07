//! The tray menu model: which items exist, which are enabled, what each command is, and the tooltip text.
//!
//! Nothing here calls the Windows API, so every rule can be tested on any machine.

use crate::model::CaptureAccess;

/// Identifier of the `Retry notification access` menu item.
pub const ID_RETRY: u32 = 1001;
/// Identifier of the `Clear all` menu item.
pub const ID_CLEAR_ALL: u32 = 1002;
/// Identifier of the `Quit` menu item.
pub const ID_QUIT: u32 = 1003;

/// Longest tooltip Windows accepts, in UTF-16 units.
pub const TOOLTIP_LIMIT: usize = 127;

/// A command the tray can run, independent of the menu id it arrived with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    /// Ask Windows for notification access again.
    RetryAccess,
    /// Remove every card from the deck.
    ClearAll,
    /// End the application.
    Quit,
}

/// Maps a menu identifier to its command; `None` for any identifier this menu does not own.
pub fn command_for_id(id: u32) -> Option<TrayCommand> {
    match id {
        ID_RETRY => Some(TrayCommand::RetryAccess),
        ID_CLEAR_ALL => Some(TrayCommand::ClearAll),
        ID_QUIT => Some(TrayCommand::Quit),
        _ => None,
    }
}

/// Returns the menu identifier of `command`.
pub fn id_for_command(command: TrayCommand) -> u32 {
    match command {
        TrayCommand::RetryAccess => ID_RETRY,
        TrayCommand::ClearAll => ID_CLEAR_ALL,
        TrayCommand::Quit => ID_QUIT,
    }
}

/// What the menu needs to know when it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuState {
    /// Current capture access reported by Windows.
    pub access: CaptureAccess,
    /// Number of cards on the deck.
    pub cards: usize,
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
    /// A horizontal line between groups of items.
    Separator,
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
        MenuItem::Separator,
        MenuItem::Command {
            id: ID_QUIT,
            label: "Quit",
            enabled: true,
        },
    ]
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
        MenuState { access, cards }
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
        assert_eq!(items.len(), 4);
        assert_eq!(items[2], MenuItem::Separator);
        assert_eq!(command(&items, ID_QUIT), ("Quit", true));
        assert!(matches!(items[3], MenuItem::Command { id: ID_QUIT, .. }));
    }

    #[test]
    fn ids_round_trip_through_commands() {
        for command in [
            TrayCommand::RetryAccess,
            TrayCommand::ClearAll,
            TrayCommand::Quit,
        ] {
            assert_eq!(command_for_id(id_for_command(command)), Some(command));
        }
    }

    #[test]
    fn unknown_id_is_not_a_command() {
        for id in [0, 1000, 1004, u32::MAX] {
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
