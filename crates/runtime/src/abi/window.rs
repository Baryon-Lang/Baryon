//! The functions `crates/driver/library/window.byn` declares with `@builtin` (decision 0072):
//! windows, what they show and what happens in them (roadmap 4.6.6).
//!
//! A window is an `int` to Baryon: its number among the open windows, 1 or more. A call with any
//! other number does nothing, because a program can write one into a `Window` of its own. No type
//! of Xlib or `AppKit` appears here.
//!
//! # Example
//!
//! ```
//! use runtime::{WindowTitle, baryon_rt_window_close, baryon_rt_window_open,
//!     baryon_rt_window_scale};
//!
//! let title = WindowTitle { bytes: b"Orbit".as_ptr(), length: 5 };
//! // SAFETY: the title's bytes are readable.
//! let window = unsafe { baryon_rt_window_open(&title, 640, 480) };
//! // Below 0 on a machine with no screen.
//! if window > 0 {
//!     assert!(baryon_rt_window_scale(window) > 0.0);
//!     baryon_rt_window_close(window);
//! }
//! // Closed, or never open: nothing happens.
//! baryon_rt_window_close(window);
//! ```

#![allow(unsafe_code, reason = "exported to compiled code")]

use super::strings::text;
use crate::window::{Content, Event, EventKind, NoPaste, Picture, open};

/// The most pixels on a side of a window, as X11 has it.
const LARGEST: i64 = 32767;

/// How many numbers describe an event: see [`baryon_rt_window_next`].
const NUMBERS: i64 = 10;

/// A `str` that compiled code lends.
#[repr(C)]
#[derive(Debug)]
pub struct WindowTitle {
    /// The UTF-8 bytes.
    pub bytes: *const u8,
    /// How many there are, with the two flags of a `str`'s length word in the top bits.
    pub length: u64,
}

/// The header of an `Array[u8, 3]` that compiled code lends.
#[repr(C)]
#[derive(Debug)]
pub struct WindowPicture {
    /// The first element.
    pub data: *const u8,
    /// Rows, columns and channels.
    pub lengths: [i64; 3],
    /// How many elements apart the elements of each are.
    pub strides: [i64; 3],
}

/// The header of an `Array[f64, 1]` that compiled code lends for writing.
#[repr(C)]
#[derive(Debug)]
pub struct WindowNumbers {
    /// The first element.
    pub data: *mut f64,
    /// How many there are.
    pub length: i64,
    /// How many elements apart they are.
    pub stride: i64,
}

/// The header of an `Array[u8, 1]` that compiled code lends.
#[repr(C)]
#[derive(Debug)]
pub struct WindowCopied {
    /// The first element.
    pub data: *const u8,
    /// How many there are.
    pub length: i64,
    /// How many elements apart they are.
    pub stride: i64,
}

/// The same that compiled code lends for writing.
#[repr(C)]
#[derive(Debug)]
pub struct WindowBytes {
    /// The first element.
    pub data: *mut u8,
    /// How many there are.
    pub length: i64,
    /// How many elements apart they are.
    pub stride: i64,
}

/// The text of `title`.
///
/// # Safety
///
/// `title` points to a [`WindowTitle`] whose bytes are readable for as long as the text is used.
unsafe fn written<'a>(title: *const WindowTitle) -> &'a str {
    // SAFETY: the caller guarantees that the pointer is readable.
    let title = unsafe { &*title };
    let length = crate::length_word::byte_count(title.length);
    // SAFETY: the caller guarantees the bytes.
    unsafe { text(title.bytes, length) }
}

/// Opens a window named `title` with `width` by `height` pixels inside, each brought into 1 to
/// 32767. Gives the window, or a number below 0 that says what failed: -1 no library for
/// windows, -2 no screen, -3 a screen without 8-bit colours, -4 a system Baryon has no windows
/// for, -5 a Mac's thread other than the first.
///
/// Cost: a few milliseconds.
///
/// # Safety
///
/// `title` points to a [`WindowTitle`] with readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_window_open(
    title: *const WindowTitle,
    width: i64,
    height: i64,
) -> i64 {
    // SAFETY: the caller guarantees the title.
    let title = unsafe { written(title) };
    let side = |length: i64| u32::try_from(length.clamp(1, LARGEST)).unwrap_or(1);
    open::open(title, side(width), side(height)).unwrap_or_else(|fault| fault as i64)
}

/// Closes `window` and frees what it held.
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_window_close(window: i64) {
    open::close(window);
}

/// Names `window` `title`.
///
/// # Safety
///
/// `title` points to a [`WindowTitle`] with readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_window_set_title(window: i64, title: *const WindowTitle) {
    // SAFETY: the caller guarantees the title.
    let title = unsafe { written(title) };
    open::with(window, |window| window.set_title(title));
}

/// How many pixels the desktop wants for each unit of a design in `window`,
/// 1 for a window that is not open.
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_window_scale(window: i64) -> f64 {
    open::with(window, |window| window.scale()).unwrap_or(1.0)
}

/// Draws `picture`, rows of columns of 3 or more channels, in `window` with its top-left pixel
/// at (`left`, `top`). Gives 1, or 0 when it has fewer channels or is a view that runs
/// backwards, and nothing was drawn.
///
/// Cost: about 2 ms for 1920 by 1080, and in proportion for a part.
///
/// # Safety
///
/// `picture` points to the header of an `Array[u8, 3]` whose elements are
/// readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_window_show(
    window: i64,
    picture: *const WindowPicture,
    left: i64,
    top: i64,
) -> i64 {
    // SAFETY: the caller guarantees the header.
    let header = unsafe { &*picture };
    let counts = |values: [i64; 3]| -> Option<[usize; 3]> {
        let [first, second, third] = values.map(|value| usize::try_from(value).ok());
        Some([first?, second?, third?])
    };
    let (Some(lengths), Some(strides)) = (counts(header.lengths), counts(header.strides)) else {
        return 0;
    };
    let bytes = match Picture::extent(lengths, strides) {
        None => return 0,
        Some(0) => &[],
        // SAFETY: the caller guarantees that every element is readable, and the array's own
        // memory joins the first to the last.
        Some(extent) => unsafe { std::slice::from_raw_parts(header.data, extent) },
    };
    let Some(picture) = Picture::new(bytes, lengths, strides) else {
        return 0;
    };
    open::with(window, |window| window.show(&picture, left, top));
    1
}

/// Waits at most `seconds` for the next event of `window`, writes it to `numbers` and gives its
/// kind, the position of a member of `EventKind`; 0 is that nothing happened, at once for a window
/// that is not open. The numbers are
/// the mouse's x and y, a width or horizontal scroll, a height or vertical scroll, a button, key
/// or character, the modifier keys, when it happened in seconds, 1 for a pen and 0 for a mouse, how
/// hard the pen is pressed, from 0 to 1, and how far it leans in degrees. A mouse has a pressure of
/// 1 and leans 0.
///
/// `seconds` is 0 to not wait, or infinity to wait without end. The thread sleeps meanwhile.
///
/// # Panics
///
/// When `numbers` holds fewer than 10 numbers side by side.
///
/// # Safety
///
/// `numbers` points to the header of an `Array[f64, 1]` that nothing else
/// uses.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_window_next(
    window: i64,
    seconds: f64,
    numbers: *mut WindowNumbers,
) -> i64 {
    // SAFETY: the caller guarantees the header.
    let header = unsafe { &*numbers };
    assert!(header.length >= NUMBERS && header.stride == 1);
    let event =
        open::with(window, |window| window.next(seconds)).unwrap_or(Event::new(EventKind::Nothing));
    // SAFETY: the array has at least as many numbers, side by side.
    unsafe { header.data.cast::<[f64; 10]>().write(described(event)) };
    event.kind as i64
}

/// The numbers that describe `event`.
fn described(event: Event) -> [f64; 10] {
    let (detail, modifiers) = (event.detail.into(), event.modifiers.into());
    let (pen, pressure, tilt) = match event.pen {
        Some(pen) => (1.0, pen.pressure, pen.tilt),
        None => (0.0, 1.0, 0.0),
    };
    [
        event.x,
        event.y,
        event.across,
        event.down,
        detail,
        modifiers,
        event.time,
        pen,
        pressure,
        tilt,
    ]
}

/// What is asked for by the number `content`: 0 is the text on the clipboard, 1 the bytes of a PNG
/// file there, and 2 the files of the oldest drop on the window that was not taken yet.
fn content(content: i64) -> Option<Content> {
    match content {
        0 => Some(Content::Text),
        1 => Some(Content::Png),
        2 => Some(Content::Files),
        _ => None,
    }
}

/// Puts `bytes` on the clipboard in the name of `window`: UTF-8 text for a `kind` of 0, a PNG file
/// for 1. Gives 1, 0 when the system refused or the window is not open, and -1 when the bytes do
/// not lie side by side, as in a view with steps, and nothing was done.
///
/// Cost: a copy of the bytes. On Linux they are gone when the window closes.
///
/// # Safety
///
/// `bytes` points to the header of an `Array[u8, 1]` whose elements are readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_window_copy(
    window: i64,
    kind: i64,
    bytes: *const WindowCopied,
) -> i64 {
    // SAFETY: the caller guarantees the header.
    let header = unsafe { &*bytes };
    let length = usize::try_from(header.length).unwrap_or(0);
    if length > 1 && header.stride != 1 {
        return -1;
    }
    let bytes = if length == 0 {
        Vec::new()
    } else {
        // SAFETY: the caller guarantees the elements, which lie side by side.
        unsafe { std::slice::from_raw_parts(header.data, length) }.to_vec()
    };
    let Some(content) = content(kind) else {
        return 0;
    };
    open::with(window, |window| window.copy(content, bytes))
        .unwrap_or(false)
        .into()
}

/// Reads what the clipboard holds as `kind`, as in [`baryon_rt_window_copy`], or for a kind of 2
/// the paths of files dropped on the window, each followed by a zero byte, and gives how many bytes
/// that is, for [`baryon_rt_window_take`] to hand over. Below 0 there is none: -1 when it
/// holds nothing of the kind, -2 when that is more than 256 MB, and -3 when the program that has
/// it did not give it within a second.
///
/// The bytes come from another program and may be anything.
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_window_paste(window: i64, kind: i64) -> i64 {
    let pasted = content(kind)
        .ok_or(NoPaste::Nothing)
        .and_then(|content| open::paste(window, content));
    match pasted {
        Ok(length) => i64::try_from(length).unwrap_or(NoPaste::TooLarge as i64),
        Err(fault) => fault as i64,
    }
}

/// Writes what [`baryon_rt_window_paste`] read last in `window` to `bytes` and forgets it.
///
/// # Panics
///
/// When `bytes` holds another number of elements than that gave, or not side by side.
///
/// # Safety
///
/// `bytes` points to the header of an `Array[u8, 1]` that nothing else uses.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_window_take(window: i64, bytes: *mut WindowBytes) {
    // SAFETY: the caller guarantees the header.
    let header = unsafe { &*bytes };
    let pasted = open::take(window);
    assert_eq!(usize::try_from(header.length), Ok(pasted.len()));
    if !pasted.is_empty() {
        assert!(pasted.len() == 1 || header.stride == 1);
        // SAFETY: the array has as many elements, side by side, and nothing else uses it.
        unsafe { std::ptr::copy_nonoverlapping(pasted.as_ptr(), header.data, pasted.len()) };
    }
}
