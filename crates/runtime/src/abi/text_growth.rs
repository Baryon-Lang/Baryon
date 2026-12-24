//! The function compiled code calls for `text += piece` (decision 0022, roadmap 1.13.37): a `str`
//! that grows where it is.

use super::text::OwnedText;
use crate::length_word::{NOT_OWNED, byte_count, grown_word};
use crate::memory;
use crate::panic::panic;

/// Appends the `length` bytes of UTF-8 at `added` to the `str` that `target` points to, for
/// `text += piece`. The text grows where it is when its memory has room, and otherwise moves to
/// memory with room for an eighth more than it needs, so building a text piece by piece costs
/// time in proportion to the text, as in `CPython`. A literal, whose bytes are a constant, is
/// copied first. The spare room belongs to the text and is freed with it.
///
/// # Panics
///
/// Ends the program with a panic when the system has no memory left.
///
/// # Safety
///
/// `target` points to a `str` as compiled code holds it, that nothing else reads or changes
/// during the call, and `added` points to `length` readable bytes, which may be the target's own.
///
/// # Example
///
/// ```
/// use runtime::{OwnedText, baryon_rt_deallocate, baryon_rt_text_append};
///
/// // A literal: the top bit of its length says its bytes are not owned.
/// let start = "mu";
/// let mut text = OwnedText { bytes: start.as_ptr().cast_mut(), length: 2 | 1 << 63 };
/// // SAFETY: the text and the piece are valid, and the text is freed once.
/// unsafe {
///     baryon_rt_text_append(&mut text, "on".as_ptr(), 2);
///     assert_eq!(std::slice::from_raw_parts(text.bytes, 4), b"muon");
///     assert_eq!(text.length, 4);
///     baryon_rt_deallocate(text.bytes, 4, 1);
/// }
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_text_append(
    target: *mut OwnedText,
    added: *const u8,
    length: usize,
) {
    if length == 0 {
        return;
    }
    // SAFETY: the caller guarantees `target` points to a `str` nothing else uses.
    let target = unsafe { &mut *target };
    let before = byte_count(target.length);
    let after = before.saturating_add(length);
    let old = target.bytes;
    let is_owned = target.length & NOT_OWNED == 0 && before > 0;
    let grown = if is_owned {
        // SAFETY: an owned text that is not empty is memory of the system allocator's.
        unsafe { memory::resize(old, before, after, roomy(after)) }
    } else {
        memory::layout(roomy(after), 1).and_then(memory::allocate)
    };
    let bytes = match grown {
        Ok(pointer) => pointer.as_ptr(),
        Err(failure) => panic(failure, None),
    };
    if !is_owned {
        // SAFETY: the target's `before` bytes are readable, and the new memory has room.
        unsafe { std::ptr::copy_nonoverlapping(old, bytes, before) };
    }
    // A piece of the target itself, as in `text += text`, moved with it.
    let within = added.addr().wrapping_sub(old.addr());
    let added = if is_owned && within < before {
        bytes.wrapping_add(within).cast_const()
    } else {
        added
    };
    // SAFETY: the memory has room for `after` bytes, more than `before`.
    let end = unsafe { bytes.add(before) };
    // SAFETY: `length` bytes fit at the end, and the piece, wherever it is, lies before them.
    unsafe { std::ptr::copy_nonoverlapping(added, end, length) };
    target.bytes = bytes;
    // SAFETY: the text's `before` bytes and the piece's `length` fill the first `after` bytes.
    let text = unsafe { std::slice::from_raw_parts(bytes, after) };
    target.length = grown_word(target.length, before, text);
}

/// The memory a text of `length` bytes that is being added to gets: up to an eighth more, in
/// steps, so most additions find room at the end of the text.
fn roomy(length: usize) -> usize {
    let step = (length.checked_next_power_of_two().unwrap_or(0) / 16).max(16);
    length.checked_next_multiple_of(step).unwrap_or(length)
}

#[cfg(test)]
mod tests {
    use super::{NOT_OWNED, OwnedText, baryon_rt_text_append, roomy};
    use crate::baryon_rt_deallocate;
    use crate::length_word::byte_count;

    /// The characters of `text`.
    #[allow(unsafe_code, reason = "reads a text under test")]
    fn read(text: &OwnedText) -> &str {
        let length = byte_count(text.length);
        // SAFETY: the text points to as many readable bytes as it says.
        str::from_utf8(unsafe { std::slice::from_raw_parts(text.bytes, length) }).unwrap()
    }

    /// Adds the `length` bytes at `added` to `text`.
    #[allow(unsafe_code, reason = "calls the function as compiled code does")]
    fn append(text: &mut OwnedText, added: *const u8, length: usize) {
        // SAFETY: each test passes a valid text and as many readable bytes as it says.
        unsafe { baryon_rt_text_append(text, added, length) };
    }

    /// A text grown a piece at a time holds every piece, and can take itself or a part of itself
    /// as the piece.
    #[test]
    #[allow(unsafe_code, reason = "frees the text as compiled code does")]
    fn a_text_grows_by_pieces_and_by_itself() {
        let literal = "é";
        let mut text = OwnedText {
            bytes: literal.as_ptr().cast_mut(),
            length: literal.len() as u64 | NOT_OWNED,
        };
        append(&mut text, literal.as_ptr(), 0);
        assert_eq!(text.length & NOT_OWNED, NOT_OWNED);
        for _ in 0..1000 {
            append(&mut text, "ab".as_ptr(), 2);
        }
        let once = format!("é{}", "ab".repeat(1000));
        assert_eq!(read(&text), once);
        let (whole, bytes) = (once.len(), text.bytes);
        append(&mut text, bytes, whole);
        assert_eq!(read(&text), once.repeat(2));
        let end = text.bytes.wrapping_add(2 * whole - 2);
        append(&mut text, end, 2);
        assert_eq!(read(&text), once.repeat(2) + "ab");
        // SAFETY: the text owns its bytes, which are freed once.
        unsafe { baryon_rt_deallocate(text.bytes, 2 * whole + 2, 1) };
    }

    /// A text that grows past 4 MiB, from where arrays are placed in larger blocks, is freed like
    /// any other, and so is one made that long in one piece and added to.
    #[test]
    #[allow(unsafe_code, reason = "frees the texts as compiled code does")]
    fn a_long_text_grows_and_is_freed() {
        let piece = "0123456789abcdef".repeat(4096);
        let mut text = OwnedText {
            bytes: piece.as_ptr().cast_mut(),
            length: piece.len() as u64 | NOT_OWNED,
        };
        for _ in 1..100 {
            append(&mut text, piece.as_ptr(), piece.len());
        }
        let bytes = text.bytes;
        append(&mut text, bytes, 100 * piece.len());
        assert_eq!(read(&text), piece.repeat(200));
        // SAFETY: the text owns its bytes, which are freed once.
        unsafe { baryon_rt_deallocate(text.bytes, 200 * piece.len(), 1) };

        let whole = piece.repeat(100);
        let mut text = OwnedText {
            bytes: whole.as_ptr().cast_mut(),
            length: whole.len() as u64 | NOT_OWNED,
        };
        append(&mut text, whole.as_ptr(), whole.len());
        assert_eq!(read(&text), whole.repeat(2));
        // SAFETY: as above.
        unsafe { baryon_rt_deallocate(text.bytes, 2 * whole.len(), 1) };
    }

    /// The room given is enough, at most an eighth more past the first few bytes, and changes
    /// rarely.
    #[test]
    fn room_grows_in_steps() {
        let mut sizes = 0;
        for length in 1..100_000 {
            let room = roomy(length);
            assert!(room >= length && room <= length + (length / 8).max(16));
            sizes += usize::from(room != roomy(length - 1));
        }
        assert!(sizes < 110, "{sizes} sizes");
        assert_eq!(roomy(0), 0);
        assert_eq!(roomy(usize::MAX), usize::MAX);
    }
}
