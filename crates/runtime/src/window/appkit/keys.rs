//! A Mac's numbers for keys, turned into the codes every system shares.

use super::super::keys::{Key, typed};
use super::super::{ALT, COMMAND, CONTROL, SHIFT};

/// The code of the key numbered `key`, whose character without modifiers is `plain`, if it has
/// one. The numbers are those of `HIToolbox/Events.h`, which name a place on the keyboard.
pub(super) fn code(key: u16, plain: Option<char>) -> u32 {
    let named = match key {
        36 | 76 => Key::Enter,
        53 => Key::Escape,
        51 => Key::Backspace,
        48 => Key::Tab,
        117 => Key::Delete,
        114 => Key::Insert,
        123 => Key::Left,
        124 => Key::Right,
        126 => Key::Up,
        125 => Key::Down,
        115 => Key::Home,
        119 => Key::End,
        116 => Key::PageUp,
        121 => Key::PageDown,
        56 | 60 => Key::Shift,
        59 | 62 => Key::Control,
        58 | 61 => Key::Alt,
        54 | 55 => Key::Command,
        57 => Key::CapsLock,
        _ => {
            const FUNCTIONS: [u16; 12] = [122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111];
            return match (
                FUNCTIONS.iter().position(|&function| function == key),
                plain,
            ) {
                (Some(position), _) => {
                    Key::function(u32::try_from(position).map_or(0, |at| at + 1))
                }
                (None, Some(character)) if is_text(character) => typed(character),
                _ => Key::Unknown.code(),
            };
        }
    };
    named.code()
}

/// Whether `character` is text, and not one that stands for a key: a control character, or one of
/// the private characters a Mac gives arrows and function keys.
pub(super) fn is_text(character: char) -> bool {
    !character.is_control() && !('\u{f700}'..='\u{f8ff}').contains(&character)
}

/// The modifiers in `flags`, the `modifierFlags` of an event.
pub(super) fn modifiers(flags: usize) -> u8 {
    [(17, SHIFT), (18, CONTROL), (19, ALT), (20, COMMAND)]
        .into_iter()
        .filter(|(bit, _)| flags >> bit & 1 != 0)
        .fold(0, |sum, (_, modifier)| sum | modifier)
}

/// Whether the modifier key numbered `key` is down after an event with `flags`, or `None` for
/// any other key. The two keys of a pair share a flag, so letting go of one while the other is
/// held is not seen.
pub(super) fn held(key: u16, flags: usize) -> Option<bool> {
    let bit = match key {
        56 | 60 => 17,
        59 | 62 => 18,
        58 | 61 => 19,
        54 | 55 => 20,
        57 => 16,
        _ => return None,
    };
    Some(flags >> bit & 1 != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Named keys, letters, function keys and modifiers.
    #[test]
    fn numbers_become_codes() {
        assert_eq!(code(123, Some('\u{f702}')), Key::Left.code());
        assert_eq!(code(0, Some('A')), u32::from('a'));
        assert_eq!(code(111, None), Key::F12.code());
        assert_eq!(code(200, Some('\u{f710}')), Key::Unknown.code());
        assert_eq!(modifiers(1 << 17 | 1 << 20), SHIFT | COMMAND);
        assert_eq!(
            (held(56, 1 << 17), held(56, 0), held(0, 0)),
            (Some(true), Some(false), None)
        );
    }
}
