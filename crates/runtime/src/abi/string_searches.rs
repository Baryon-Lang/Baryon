//! The functions compiled code calls for the methods of `str` that look for a text inside
//! another (roadmap 1.7.91): `find` and `rfind` between two positions, `index` and `rindex`,
//! `removeprefix` and `removesuffix`, and `replace` with a count.
//!
//! A `str` arrives and goes back as `string_methods` says: an address and a byte count with the
//! static flag masked off, and a new [`OwnedText`] the caller owns.

use super::numbers::{RaisedValueError, finish};
use super::string_methods::text;
use super::text::{OwnedText, owned};
use crate::strings::{self, Origin};

/// The position of an occurrence of the text at `needle` in the characters `start` up to `end`
/// of the text at `text`, or -1 when there is none: the last one when `last` is true, as
/// Python's `text.rfind(needle, start, end)`, and otherwise the first, as `find`. 0 and
/// `i64::MAX` mean the whole text.
///
/// # Safety
///
/// Each pointer points to its length's readable bytes of UTF-8, or the length is 0.
///
/// # Example
///
/// ```
/// use runtime::baryon_rt_str_find_within;
///
/// let (text, needle) = ("Ångström", "r");
/// // SAFETY: the pointers and lengths are the constants'.
/// let found = unsafe {
///     baryon_rt_str_find_within(
///         text.as_ptr(), text.len(), needle.as_ptr(), 1, 0, i64::MAX, true,
///     )
/// };
/// assert_eq!(found, 5);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_find_within(
    text: *const u8,
    length: usize,
    needle: *const u8,
    needle_length: usize,
    start: i64,
    end: i64,
    last: bool,
) -> i64 {
    // SAFETY: the caller guarantees both are readable UTF-8.
    let text = unsafe { self::text(text, length) };
    // SAFETY: as for the text.
    let needle = unsafe { self::text(needle, needle_length) };
    strings::find_within(text, needle, (start, end), Origin::from_flag(last)).unwrap_or(-1)
}

/// `text.index(needle, start, end)`, or `rindex` when `last` is true: writes the position
/// [`baryon_rt_str_find_within`] gives to `out`, or raises a `ValueError` into `error` when there
/// is none, and returns whether it failed.
///
/// # Safety
///
/// Each text pointer points to its length's readable bytes of UTF-8, or the length is 0; `out`
/// points to a writable `i64` and `error` to a writable [`RaisedValueError`].
#[allow(
    clippy::too_many_arguments,
    reason = "two texts, two positions, the end to search from and two results"
)]
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_index(
    text: *const u8,
    length: usize,
    needle: *const u8,
    needle_length: usize,
    start: i64,
    end: i64,
    last: bool,
    out: *mut i64,
    error: *mut RaisedValueError,
) -> bool {
    // SAFETY: the caller guarantees both are readable UTF-8.
    let text = unsafe { self::text(text, length) };
    // SAFETY: as for the text.
    let needle = unsafe { self::text(needle, needle_length) };
    let found = strings::find_within(text, needle, (start, end), Origin::from_flag(last))
        .ok_or_else(|| "substring not found".to_owned());
    // SAFETY: the caller guarantees both outputs are writable.
    unsafe { finish(found, out, error) }
}

/// The text at `text` without the text at `needle` at its start, or at its end when `end` is
/// true, as a new `str`: Python's `removeprefix` and `removesuffix`. A text that does not start
/// or end with it is copied whole.
///
/// # Panics
///
/// Ends the program with a panic when the system has no memory left.
///
/// # Safety
///
/// Each pointer points to its length's readable bytes of UTF-8, or the length is 0.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_remove_affix(
    text: *const u8,
    length: usize,
    needle: *const u8,
    needle_length: usize,
    end: bool,
) -> OwnedText {
    // SAFETY: the caller guarantees both are readable UTF-8.
    let text = unsafe { self::text(text, length) };
    // SAFETY: as for the text.
    let needle = unsafe { self::text(needle, needle_length) };
    let without = if end {
        text.strip_suffix(needle)
    } else {
        text.strip_prefix(needle)
    };
    owned(without.unwrap_or(text))
}

/// The text at `text` with its first `count` occurrences of the text at `old` replaced by the
/// text at `new`, every one when `count` is negative, as a new `str`: Python's
/// `text.replace(old, new, count)`.
///
/// # Panics
///
/// Ends the program with a panic when the system has no memory left.
///
/// # Safety
///
/// Each pointer points to its length's readable bytes of UTF-8, or the length is 0.
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_str_replace_at_most(
    text: *const u8,
    length: usize,
    old: *const u8,
    old_length: usize,
    new: *const u8,
    new_length: usize,
    count: i64,
) -> OwnedText {
    // SAFETY: the caller guarantees the texts are readable UTF-8.
    let text = unsafe { self::text(text, length) };
    // SAFETY: as for the text.
    let old = unsafe { self::text(old, old_length) };
    // SAFETY: as for the text.
    let new = unsafe { self::text(new, new_length) };
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    owned(&text.replacen(old, new, count))
}
