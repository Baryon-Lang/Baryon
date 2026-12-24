//! The code of each key, the same on every system.
//!
//! A key that types a character has the character's Unicode code point, in lower case, so Shift
//! and Caps Lock do not change which key it is. Any other key has a number from [`FIRST`] up,
//! past every code point. `window.byn` turns a code into a name, such as `"a"` or `"left"`, by
//! the position in the list below, so a key is added at the end and never moved.

/// The code of the first key that types no character: one past the last Unicode code point.
const FIRST: u32 = 0x11_0000;

/// The keys that type no character, in the order `_KEYS` in `crates/driver/library/window.byn`
/// names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub(super) enum Key {
    /// A key the list does not have.
    Unknown = FIRST,
    /// Enter or Return, on the main keys or the number pad.
    Enter,
    /// Escape.
    Escape,
    /// Backspace, which is named delete on a Mac's keyboard.
    Backspace,
    /// Tab, with or without Shift.
    Tab,
    /// Delete, to the right of the text cursor.
    Delete,
    /// Insert.
    Insert,
    /// The left arrow.
    Left,
    /// The right arrow.
    Right,
    /// The up arrow.
    Up,
    /// The down arrow.
    Down,
    /// Home.
    Home,
    /// End.
    End,
    /// Page up.
    PageUp,
    /// Page down.
    PageDown,
    /// Either Shift key.
    Shift,
    /// Either Control key.
    Control,
    /// Either Alt key, or Option on a Mac.
    Alt,
    /// The Command key of a Mac, or the Windows key elsewhere.
    Command,
    /// Caps Lock.
    CapsLock,
    /// F1. F2 to F12 follow it.
    F1,
    /// F12, which fixes where the function keys end.
    #[allow(dead_code, reason = "it says how many function keys there are")]
    F12 = Key::F1 as u32 + 11,
}

impl Key {
    /// The key's code.
    pub(super) const fn code(self) -> u32 {
        self as u32
    }

    /// The code of function key `number`, 1 to 12, or of [`Key::Unknown`].
    pub(super) fn function(number: u32) -> u32 {
        match number {
            1..=12 => Self::F1.code() + number - 1,
            _ => Self::Unknown.code(),
        }
    }
}

/// The code of the key that types `character`.
pub(super) fn typed(character: char) -> u32 {
    let mut lower = character.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(one), None) => u32::from(one),
        _ => u32::from(character),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shift does not change which key it is, a letter whose lower case is two characters keeps
    /// its own code, and function keys are in a row.
    #[test]
    fn codes_are_the_same_with_shift() {
        assert_eq!(typed('A'), typed('a'));
        assert_eq!(typed('É'), 0xe9);
        assert_eq!(typed('İ'), 0x130);
        assert_eq!(Key::Enter.code(), FIRST + 1);
        assert_eq!(Key::function(1), Key::F1.code());
        assert_eq!(Key::function(12), Key::F12.code());
        assert_eq!(Key::function(13), Key::Unknown.code());
    }
}
