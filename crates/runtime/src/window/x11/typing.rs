//! Text from keys: the input method, which joins a dead key and a letter into `é` and turns
//! several keys into one character of Chinese, Japanese or Korean.
//!
//! An input method is usually another program, the one that `XMODIFIERS` names. It may not run,
//! and it may end while a window is open. The window then types with the method inside Xlib,
//! which knows dead keys, and without that, with what each key says by itself.

#![allow(unsafe_code, reason = "calls Xlib")]

use super::library::{Calls, DestroyCallback, Handle, Id, Report};
use std::cell::Cell;
use std::ffi::{CStr, c_char, c_int, c_ulong};
use std::ptr::{null, null_mut};

unsafe extern "C" {
    /// `setlocale(3)`: chooses the language of a part of C's library.
    fn setlocale(category: c_int, name: *const c_char) -> *const c_char;
}

/// `LC_CTYPE`, the characters of typed text.
const TYPED_TEXT: c_int = 0;

/// The person's own input method.
const OWN: &CStr = c"";

/// The input method inside Xlib, which needs no other program.
const BUILT_IN: &CStr = c"@im=none";

/// The bytes of text most key presses fit in.
const TEXT_ROOM: usize = 256;

/// `XBufferOverflow`: the text did not fit, and the length says how much room it needs.
const TOO_LONG: c_int = -1;

/// The input method of one window.
pub(super) struct Typing {
    /// The connection to the method, or null.
    method: Handle,
    /// The method's state for the window, or null.
    context: Handle,
    /// Whether the method has ended by itself, and Xlib freed `method` and `context`. Xlib holds
    /// its address, so it stays in one place.
    ended: Box<Cell<bool>>,
}

/// Notes in the `Cell<bool>` at `ended` that the method is gone. Xlib calls it just before it
/// frees the method and its contexts.
unsafe extern "C" fn note_end(_method: Handle, ended: Handle, _nothing: Handle) {
    // SAFETY: the address is the one `Typing::connect` gave, of a box that lives until the
    // method is closed or has ended.
    unsafe { &*ended.cast::<Cell<bool>>() }.set(true);
}

impl Typing {
    /// Before a method is opened: keys type what they say by themselves.
    pub(super) fn none() -> Self {
        Self {
            method: null_mut(),
            context: null_mut(),
            ended: Box::new(Cell::new(false)),
        }
    }

    /// Opens the person's input method for `window` of `display`, or else the one in Xlib.
    pub(super) fn open(calls: &Calls, display: Handle, window: Id) -> Self {
        // SAFETY: the name ends in a zero byte; an empty one takes the person's settings.
        unsafe { setlocale(TYPED_TEXT, c"".as_ptr()) };
        Self::connect(calls, display, window, OWN)
            .or_else(|| Self::connect(calls, display, window, BUILT_IN))
            .unwrap_or_else(Self::none)
    }

    /// Opens the input method that `name` says, or gives `None` when it does not answer.
    fn connect(calls: &Calls, display: Handle, window: Id, name: &CStr) -> Option<Self> {
        let mut typing = Self::none();
        // SAFETY: the name ends in a zero byte.
        unsafe { (calls.modifiers)(name.as_ptr()) };
        // SAFETY: the connection is open, and the three nulls take the usual settings.
        typing.method = unsafe { (calls.open_method)(display, null_mut(), null(), null()) };
        if typing.method.is_null() {
            return None;
        }
        let callback = DestroyCallback {
            data: std::ptr::from_ref::<Cell<bool>>(&typing.ended)
                .cast_mut()
                .cast(),
            call: note_end,
        };
        // SAFETY: the method is open. The list is one name, ending in a zero byte, with a value
        // of the type `Xlib.h` gives it, which Xlib copies, and ends in null.
        unsafe {
            (calls.set_method)(
                typing.method,
                c"destroyCallback".as_ptr(),
                &raw const callback,
                null::<c_char>(),
            )
        };
        // The system draws what is being typed in a window of its own.
        let style: c_ulong = 0x8 | 0x400;
        // SAFETY: the method is open, and the list is as above.
        typing.context = unsafe {
            (calls.create_context)(
                typing.method,
                c"inputStyle".as_ptr(),
                style,
                c"clientWindow".as_ptr(),
                window,
                null::<c_char>(),
            )
        };
        if typing.context.is_null() || typing.ended.get() {
            typing.close(calls);
            return None;
        }
        Some(typing)
    }

    /// Changes to the method in Xlib when the one in use has ended. Called after each event,
    /// since Xlib learns of the end from one.
    pub(super) fn replace_ended(&mut self, calls: &Calls, display: Handle, window: Id) {
        if self.ended.get() {
            *self = Self::connect(calls, display, window, BUILT_IN).unwrap_or_else(Self::none);
        }
    }

    /// The context, or `None` when there is none or it has ended.
    fn usable(&self) -> Option<Handle> {
        (!self.context.is_null() && !self.ended.get()).then_some(self.context)
    }

    /// Tells the method that the window received the keyboard, or lost it.
    pub(super) fn focus(&self, calls: &Calls, gained: bool) {
        let tell = if gained {
            calls.focus_context
        } else {
            calls.blur_context
        };
        if let Some(context) = self.usable() {
            // SAFETY: the context is open.
            unsafe { tell(context) };
        }
    }

    /// The text that the key press `report` finished, often none.
    pub(super) fn text(&self, calls: &Calls, report: &mut Report) -> String {
        let Some(context) = self.usable() else {
            return plain(calls, report);
        };
        let mut room = vec![0_u8; TEXT_ROOM];
        loop {
            let (mut symbol, mut status): (Id, c_int) = (0, 0);
            let size = c_int::try_from(room.len()).unwrap_or(c_int::MAX);
            // SAFETY: the context is open, the report is a key press, and the text has `size`
            // bytes of room.
            let length = unsafe {
                (calls.text)(
                    context,
                    &raw mut *report,
                    room.as_mut_ptr(),
                    size,
                    &raw mut symbol,
                    &raw mut status,
                )
            };
            let length = usize::try_from(length).unwrap_or(0);
            if status == TOO_LONG && length > room.len() {
                room.resize(length, 0);
                continue;
            }
            // 2 and 4 are the answers with text.
            if status != 2 && status != 4 {
                return String::new();
            }
            room.truncate(length);
            return String::from_utf8_lossy(&room).into_owned();
        }
    }

    /// Closes the method, unless it has ended. Closing tells the method's program, which may
    /// turn out to be gone, so each step looks again.
    pub(super) fn close(&mut self, calls: &Calls) {
        if let Some(context) = self.usable() {
            // SAFETY: the context is open, and nothing uses it after this.
            unsafe { (calls.destroy_context)(context) };
        }
        if !self.method.is_null() && !self.ended.get() {
            // SAFETY: the method is open, and nothing uses it after this.
            unsafe { (calls.close_method)(self.method) };
        }
        self.context = null_mut();
        self.method = null_mut();
    }
}

/// What the key press `report` types without an input method: the character of its symbol.
fn plain(calls: &Calls, report: &mut Report) -> String {
    let mut symbol: Id = 0;
    // SAFETY: the report is a key press. There is no room for text, only for the symbol, and
    // null is no state of a dead key.
    unsafe { (calls.plain_text)(&raw mut *report, null_mut(), 0, &raw mut symbol, null_mut()) };
    character(symbol).map(String::from).unwrap_or_default()
}

/// The character of a `KeySym`: Latin-1, whose numbers are Unicode's, the number pad's, and any
/// other character of Unicode by its own number.
fn character(symbol: c_ulong) -> Option<char> {
    let symbol = u32::try_from(symbol).ok()?;
    match symbol {
        0x20..=0x7e | 0xa0..=0xff => char::from_u32(symbol),
        0xffaa..=0xffb9 => char::from_u32(symbol - 0xff80),
        0x0100_0100..=0x0110_ffff => char::from_u32(symbol - 0x0100_0000),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Letters, accents, the number pad and other scripts are characters; named keys are not.
    #[test]
    fn symbols_are_characters() {
        assert_eq!(character(0x41), Some('A'));
        assert_eq!(character(0xe9), Some('é'));
        assert_eq!(character(0xffb7), Some('7'));
        assert_eq!(character(0x0100_0416), Some('Ж'));
        assert_eq!(character(0xff0d), None);
        assert_eq!(character(c_ulong::MAX), None);
    }

    /// Stands for closing a method or a context that Xlib freed already.
    unsafe extern "C" fn freed_twice(_freed: Handle) {
        panic!("closed after it had ended");
    }

    /// `freed_twice` with the type of `XCloseIM`.
    unsafe extern "C" fn method_freed_twice(_freed: Handle) -> c_int {
        panic!("closed after it had ended");
    }

    /// A method that ended by itself is not used or closed again, because Xlib has freed it.
    #[test]
    fn a_method_that_ended_is_not_closed() {
        // `Err` on a machine without Xlib.
        let Ok(mut calls) = Calls::open() else {
            return;
        };
        calls.destroy_context = freed_twice;
        calls.focus_context = freed_twice;
        calls.close_method = method_freed_twice;
        let mut typing = Typing::none();
        typing.method = std::ptr::dangling_mut::<u8>().cast();
        typing.context = typing.method;
        let ended = std::ptr::from_ref::<Cell<bool>>(&typing.ended);
        // SAFETY: the address is of the box in `typing`.
        unsafe { note_end(typing.method, ended.cast_mut().cast(), null_mut()) };
        typing.focus(&calls, true);
        typing.close(&calls);
        assert!(typing.method.is_null());
    }
}
