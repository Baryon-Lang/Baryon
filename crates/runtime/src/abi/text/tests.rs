//! Texts handed to compiled code: what they hold, and which block of memory holds them.

use super::{SMALLEST_BLOCK, handed_over};
use crate::baryon_rt_deallocate;
use crate::length_word::byte_count;
use std::ptr::NonNull;

/// A text of `length` bytes built with room for `room` of them.
fn built(length: usize, room: usize) -> String {
    let mut text = String::with_capacity(room);
    text.extend(std::iter::repeat_n('x', length));
    text
}

#[test]
#[allow(
    unsafe_code,
    reason = "reads and frees the texts as compiled code does"
)]
fn a_text_is_handed_over_whole_and_a_short_one_where_it_is() {
    for (length, room) in [(1, 24), (17, 24), (24, 24), (3, 100), (30, 100), (100, 100)] {
        let text = built(length, room);
        let block = text.as_ptr();
        let owned = handed_over(text);
        assert_eq!(byte_count(owned.length), length);
        // SAFETY: the text owns as many readable bytes as it says.
        let bytes = unsafe { std::slice::from_raw_parts(owned.bytes, length) };
        assert_eq!(bytes, "x".repeat(length).as_bytes());
        if room == SMALLEST_BLOCK {
            assert_eq!(owned.bytes.cast_const(), block);
        }
        // SAFETY: the text owns its bytes, which are freed once.
        unsafe { baryon_rt_deallocate(owned.bytes, length, 1) };
    }
}

#[test]
fn an_empty_text_holds_no_block() {
    for room in [0, 24, 100] {
        let owned = handed_over(built(0, room));
        assert_eq!(byte_count(owned.length), 0);
        assert_eq!(owned.bytes, NonNull::dangling().as_ptr());
    }
}
