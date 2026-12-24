//! The function `crates/driver/library/datetime_iso.byn` declares with `@builtin` (decision 0072):
//! one byte of a text, which reads the usual form of a date and time without a list of its
//! characters (roadmap 1.7.145).

#![allow(unsafe_code, reason = "exported to compiled code")]

/// A `str` that compiled code lends to [`baryon_rt_datetime_iso_letter`].
#[repr(C)]
#[derive(Debug)]
pub struct DatedText {
    /// The UTF-8 bytes.
    pub bytes: *const u8,
    /// How many there are, with the two flags of a `str`'s length word in the top bits.
    pub length: u64,
}

/// The byte of `text` at `at`, or -1 when the text has none there.
///
/// # Safety
///
/// `text` points to a [`DatedText`] with readable bytes.
///
/// # Example
///
/// ```
/// use runtime::{DatedText, baryon_rt_datetime_iso_letter};
///
/// let text = DatedText { bytes: "2026".as_ptr(), length: 4 };
/// // SAFETY: the text is a constant.
/// let letter = |at| unsafe { baryon_rt_datetime_iso_letter(&text, at) };
/// assert_eq!([letter(0), letter(3), letter(4), letter(-1)], [50, 54, -1, -1]);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_datetime_iso_letter(text: *const DatedText, at: i64) -> i64 {
    // SAFETY: the caller guarantees that the pointer is readable.
    let text = unsafe { &*text };
    match usize::try_from(at) {
        Ok(at) if at < crate::length_word::byte_count(text.length) => {
            // SAFETY: `at` is below the number of bytes the caller guarantees.
            let letter = unsafe { text.bytes.add(at) };
            // SAFETY: as above.
            i64::from(unsafe { *letter })
        }
        _ => -1,
    }
}
