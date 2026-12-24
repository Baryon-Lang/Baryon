//! The functions compiled code calls for the everyday methods of `str` (roadmap 1.7.74):
//! `count`, `isdigit`, `title`, `ljust`, `rjust` and `center`, and for `chr` and `ord` (roadmap
//! 1.7.71); and for `isalpha` and the tests beside it, `capitalize`, `swapcase` and `zfill`
//! (roadmap 1.7.91). `splitlines`, which makes a `list[str]`, is in `string_lists`.
//!
//! A `str` arrives and goes back as `string_methods` says: an address and a byte count with the
//! static flag masked off, and a new [`OwnedText`] the caller owns.

use super::string_methods::text;
use super::text::{OwnedText, handed_over, owned};
use crate::panic::{Failure, panic};
use crate::strings::{self, Kind, Side};

/// How many times the text at `needle` occurs in the characters `start` up to `end` of the text
/// at `text`, as Python's `text.count(needle, start, end)`; 0 and `i64::MAX` mean the whole text.
///
/// # Safety
///
/// Each pointer points to its length's readable bytes of UTF-8, or the length is 0.
///
/// # Example
///
/// ```
/// use runtime::baryon_rt_str_count;
///
/// let (text, needle) = ("banana", "a");
/// // SAFETY: the pointers and lengths are the constants'.
/// let found = unsafe {
///     baryon_rt_str_count(text.as_ptr(), text.len(), needle.as_ptr(), 1, 0, i64::MAX)
/// };
/// assert_eq!(found, 3);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_count(
    text: *const u8,
    length: usize,
    needle: *const u8,
    needle_length: usize,
    start: i64,
    end: i64,
) -> i64 {
    // SAFETY: the caller guarantees both are readable UTF-8.
    let text = unsafe { self::text(text, length) };
    // SAFETY: as for the text.
    let needle = unsafe { self::text(needle, needle_length) };
    strings::count(text, needle, start, end)
}

/// Whether the text at `text` has a character and every one is a digit, as Python's `isdigit`.
///
/// # Safety
///
/// `text` points to `length` readable bytes of UTF-8, or `length` is 0.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_is_digit(text: *const u8, length: usize) -> bool {
    // SAFETY: the caller guarantees the text is readable UTF-8.
    strings::is_digits(unsafe { self::text(text, length) })
}

/// The text at `text` in title case, as a new `str`, as Python's `title`.
///
/// # Panics
///
/// Ends the program with a panic when the system has no memory left.
///
/// # Safety
///
/// `text` points to `length` readable bytes of UTF-8, or `length` is 0.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_title(text: *const u8, length: usize) -> OwnedText {
    // SAFETY: the caller guarantees the text is readable UTF-8.
    handed_over(strings::title(unsafe { self::text(text, length) }))
}

/// The text at `text` made `width` characters long with the character of the text at `fill`, as
/// a new `str`. `side` says where the padding goes: 0 for both sides (`center`), 1 for before
/// the text (`rjust`) and 2 for after it (`ljust`). Compiled code checks first that `fill` is one
/// character.
///
/// # Panics
///
/// Ends the program with a panic when the system has no memory for the result.
///
/// # Safety
///
/// Each pointer points to its length's readable bytes of UTF-8, or the length is 0.
///
/// # Example
///
/// ```
/// use runtime::{baryon_rt_deallocate, baryon_rt_str_pad};
///
/// let (text, fill) = ("7", "0");
/// // SAFETY: the pointers and lengths are the constants'; the result is freed once.
/// unsafe {
///     let padded = baryon_rt_str_pad(text.as_ptr(), 1, 3, fill.as_ptr(), 1, 1);
///     assert_eq!(std::slice::from_raw_parts(padded.bytes, 3), b"007");
///     baryon_rt_deallocate(padded.bytes, padded.length as usize, 1);
/// }
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_pad(
    text: *const u8,
    length: usize,
    width: i64,
    fill: *const u8,
    fill_length: usize,
    side: i32,
) -> OwnedText {
    // SAFETY: the caller guarantees both are readable UTF-8.
    let text = unsafe { self::text(text, length) };
    // SAFETY: as for the text.
    let fill = unsafe { self::text(fill, fill_length) };
    let fill = fill.chars().next().unwrap_or(' ');
    match strings::pad(text, width, fill, Side::from_code(side)) {
        Ok(padded) => handed_over(padded),
        Err(bytes) => panic(Failure::OutOfMemory { bytes }, None),
    }
}

/// The character whose code point is `code`, as a new `str` of one character: Python's
/// `chr(code)`. Compiled code checks first that there is one; without one the text is empty.
///
/// # Panics
///
/// Ends the program with a panic when the system has no memory left.
///
/// # Example
///
/// ```
/// use runtime::{baryon_rt_deallocate, baryon_rt_str_from_code};
///
/// let letter = baryon_rt_str_from_code(65);
/// // SAFETY: the runtime made one byte, freed once.
/// unsafe {
///     assert_eq!(*letter.bytes, b'A');
///     baryon_rt_deallocate(letter.bytes, 1, 1);
/// }
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_str_from_code(code: i64) -> OwnedText {
    let character = u32::try_from(code).ok().and_then(char::from_u32);
    owned(&character.map(String::from).unwrap_or_default())
}

/// The code point of the first character of the text at `text`: Python's `ord(character)`.
/// Compiled code checks first that the text is one character; empty text gives 0.
///
/// # Safety
///
/// `text` points to `length` readable bytes of UTF-8, or `length` is 0.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_code_of(text: *const u8, length: usize) -> i64 {
    // SAFETY: the caller guarantees the text is readable UTF-8.
    let text = unsafe { self::text(text, length) };
    text.chars()
        .next()
        .map_or(0, |first| i64::from(u32::from(first)))
}

/// Whether the text at `text` has a character and is of the kind `kind`: 0 for `isalpha`, 1 for
/// `isalnum`, 2 for `isdecimal`, 3 for `isnumeric`, 4 for `isspace`, 5 for `islower` and 6 for
/// `isupper`, each as Python's.
///
/// # Safety
///
/// `text` points to `length` readable bytes of UTF-8, or `length` is 0.
///
/// # Example
///
/// ```
/// use runtime::baryon_rt_str_is_kind;
///
/// // SAFETY: the pointers and lengths are the constants'.
/// unsafe {
///     assert!(baryon_rt_str_is_kind("é".as_ptr(), 2, 0));
///     assert!(!baryon_rt_str_is_kind("7".as_ptr(), 1, 0));
/// }
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_is_kind(text: *const u8, length: usize, kind: i32) -> bool {
    // SAFETY: the caller guarantees the text is readable UTF-8.
    strings::is_kind(unsafe { self::text(text, length) }, Kind::from_code(kind))
}

/// The text at `text` with its first character in title case and the others in lower case, as a
/// new `str`, as Python's `capitalize`.
///
/// # Panics
///
/// Ends the program with a panic when the system has no memory left.
///
/// # Safety
///
/// `text` points to `length` readable bytes of UTF-8, or `length` is 0.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_capitalize(text: *const u8, length: usize) -> OwnedText {
    // SAFETY: the caller guarantees the text is readable UTF-8.
    owned(&strings::capitalize(unsafe { self::text(text, length) }))
}

/// The text at `text` with upper case letters in lower case and lower case ones in upper case,
/// as a new `str`, as Python's `swapcase`.
///
/// # Panics
///
/// Ends the program with a panic when the system has no memory left.
///
/// # Safety
///
/// `text` points to `length` readable bytes of UTF-8, or `length` is 0.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_swap_case(text: *const u8, length: usize) -> OwnedText {
    // SAFETY: the caller guarantees the text is readable UTF-8.
    owned(&strings::swap_case(unsafe { self::text(text, length) }))
}

/// The text at `text` made `width` characters long with zeros before it, after a sign that
/// starts it, as a new `str`, as Python's `zfill`.
///
/// # Panics
///
/// Ends the program with a panic when the system has no memory for the result.
///
/// # Safety
///
/// `text` points to `length` readable bytes of UTF-8, or `length` is 0.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_zero_fill(
    text: *const u8,
    length: usize,
    width: i64,
) -> OwnedText {
    // SAFETY: the caller guarantees the text is readable UTF-8.
    match strings::zero_fill(unsafe { self::text(text, length) }, width) {
        Ok(filled) => owned(&filled),
        Err(bytes) => panic(Failure::OutOfMemory { bytes }, None),
    }
}
