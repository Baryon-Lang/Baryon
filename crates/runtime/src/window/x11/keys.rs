//! Xlib's numbers for keys, turned into the codes every system shares.

use super::super::keys::{Key, typed};
use super::super::{ALT, COMMAND, CONTROL, SHIFT};
use std::ffi::{c_uint, c_ulong};

/// The code of the key whose meaning without modifiers is `symbol`, a `KeySym`.
pub(super) fn code(symbol: c_ulong) -> u32 {
    let Ok(symbol) = u32::try_from(symbol) else {
        return Key::Unknown.code();
    };
    let key = match symbol {
        // The number pad's digits and signs, which Xlib numbers after the ASCII ones.
        0xffaa..=0xffb9 => return symbol - 0xff80,
        0xff0d | 0xff8d => Key::Enter,
        0xff1b => Key::Escape,
        0xff08 => Key::Backspace,
        0xff09 | 0xfe20 => Key::Tab,
        0xffff | 0xff9f => Key::Delete,
        0xff63 | 0xff9e => Key::Insert,
        0xff51 | 0xff96 => Key::Left,
        0xff53 | 0xff98 => Key::Right,
        0xff52 | 0xff97 => Key::Up,
        0xff54 | 0xff99 => Key::Down,
        0xff50 | 0xff95 => Key::Home,
        0xff57 | 0xff9c => Key::End,
        0xff55 | 0xff9a => Key::PageUp,
        0xff56 | 0xff9b => Key::PageDown,
        0xffe1 | 0xffe2 => Key::Shift,
        0xffe3 | 0xffe4 => Key::Control,
        // Alt, Meta and the right Alt key of keyboards that call it AltGr.
        0xffe7..=0xffea | 0xfe03 => Key::Alt,
        0xffeb | 0xffec => Key::Command,
        0xffe5 => Key::CapsLock,
        0xffbe..=0xffc9 => return Key::function(symbol - 0xffbe + 1),
        // Latin-1, whose numbers are Unicode's, and any other character of Unicode.
        0x20..=0x7e | 0xa0..=0xff => return char::from_u32(symbol).map_or(symbol, typed),
        0x0100_0100..=0x0110_ffff => {
            let character = char::from_u32(symbol - 0x0100_0000);
            return character.map_or(Key::Unknown.code(), typed);
        }
        _ => Key::Unknown,
    };
    key.code()
}

/// The modifiers in `state`, the keys and buttons an event says were down. Alt and the Windows
/// key are the first and fourth of X's five spare modifiers, as every common desktop sets them.
pub(super) fn modifiers(state: c_uint) -> u8 {
    [(0x1, SHIFT), (0x4, CONTROL), (0x8, ALT), (0x40, COMMAND)]
        .into_iter()
        .filter(|(bit, _)| state & bit != 0)
        .fold(0, |sum, (_, modifier)| sum | modifier)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Letters, digits on the pad, accents, other scripts and named keys, with the numbers of
    /// `keysymdef.h`.
    #[test]
    fn symbols_become_codes() {
        assert_eq!(code(0x41), u32::from('a'));
        assert_eq!(code(0xffb7), u32::from('7'));
        assert_eq!(code(0xffab), u32::from('+'));
        assert_eq!(code(0xc9), u32::from('é'));
        assert_eq!(code(0x0100_0416), u32::from('ж'));
        assert_eq!(code(0xff51), Key::Left.code());
        assert_eq!(code(0xffc9), Key::F12.code());
        assert_eq!(code(0x1234_5678), Key::Unknown.code());
        assert_eq!(modifiers(0x1 | 0x40 | 0x100), SHIFT | COMMAND);
    }
}
