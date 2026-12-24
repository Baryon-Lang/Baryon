//! The functions `crates/driver/library/sort_keys.byn` declares with `@builtin` (decision 0072):
//! the bytes of a text as numbers, which a sort compares without reading the text again (roadmap
//! 1.7.140).

#![allow(unsafe_code, reason = "exported to compiled code")]

/// How many bytes of a text [`baryon_rt_sort_keys_piece`] gives at once.
const PIECE: usize = 6;

/// A `str` that compiled code lends.
#[repr(C)]
#[derive(Debug)]
pub struct SortedText {
    /// The UTF-8 bytes.
    pub bytes: *const u8,
    /// How many there are, with the two flags of a `str`'s length word in the top bits.
    pub length: u64,
}

impl SortedText {
    /// The text's bytes.
    ///
    /// # Safety
    ///
    /// The bytes are readable for as long as the result is used.
    unsafe fn bytes(&self) -> &[u8] {
        let length = crate::length_word::byte_count(self.length);
        if length == 0 {
            return &[];
        }
        // SAFETY: the caller guarantees the bytes.
        unsafe { std::slice::from_raw_parts(self.bytes, length) }
    }
}

/// The six bytes of `text` from the byte `start` as a number, with how many bytes there are from
/// there, at most 7, in the three bits below them. Of two texts alike before `start`, the one with
/// the smaller number comes first, and texts of one number are alike to their ends, unless the
/// lowest three bits say 7: then they are alike for six bytes more.
///
/// The number is below `2**51`, so an `f64` holds it exactly.
///
/// # Safety
///
/// `text` points to a [`SortedText`] with readable bytes.
///
/// # Example
///
/// ```
/// use runtime::{SortedText, baryon_rt_sort_keys_piece};
///
/// let text = |text: &'static str| SortedText { bytes: text.as_ptr(), length: text.len() as u64 };
/// // SAFETY: the texts are constants.
/// let piece = |word, start| unsafe { baryon_rt_sort_keys_piece(&text(word), start) };
/// assert!(piece("ab", 0) < piece("ab\0", 0) && piece("ab\0", 0) < piece("b", 0));
/// assert_eq!(piece("name12345", 4), 0x3132_3334_3500 << 3 | 5);
/// assert_eq!(piece("name12345", 0) & 7, 7);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_sort_keys_piece(text: *const SortedText, start: i64) -> i64 {
    // SAFETY: the caller guarantees that the pointer is readable.
    let text = unsafe { &*text };
    // SAFETY: the caller guarantees the bytes.
    let bytes = unsafe { text.bytes() };
    let rest = usize::try_from(start)
        .ok()
        .and_then(|start| bytes.get(start..))
        .unwrap_or_default();
    let eight = rest.first_chunk::<8>().copied().unwrap_or_else(|| {
        let mut eight = [0; 8];
        for (byte, &found) in eight.iter_mut().zip(rest) {
            *byte = found;
        }
        eight
    });
    let six = u64::from_be_bytes(eight) >> 16;
    (six << 3 | rest.len().min(PIECE + 1) as u64).cast_signed()
}

/// How many bytes `first` and `second` begin with that are the same, `most` at most, when the first
/// `start` are known to be.
///
/// # Safety
///
/// Both point to a [`SortedText`] with readable bytes.
///
/// # Example
///
/// ```
/// use runtime::{SortedText, baryon_rt_sort_keys_alike};
///
/// let text = |text: &'static str| SortedText { bytes: text.as_ptr(), length: text.len() as u64 };
/// // SAFETY: the texts are constants.
/// let alike = |start, most| unsafe {
///     baryon_rt_sort_keys_alike(&text("star"), &text("stay on"), start, most)
/// };
/// assert_eq!([alike(0, 100), alike(2, 100), alike(0, 2)], [3, 3, 2]);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_sort_keys_alike(
    first: *const SortedText,
    second: *const SortedText,
    start: i64,
    most: i64,
) -> i64 {
    // SAFETY: the caller guarantees that the pointer is readable.
    let first = unsafe { &*first };
    // SAFETY: as above.
    let second = unsafe { &*second };
    // SAFETY: the caller guarantees the bytes.
    let first = unsafe { first.bytes() };
    // SAFETY: as above.
    let second = unsafe { second.bytes() };
    let mut alike = start;
    let known = usize::try_from(start).unwrap_or_default();
    for (a, b) in first.iter().zip(second).skip(known) {
        if alike >= most || a != b {
            break;
        }
        alike += 1;
    }
    alike
}
