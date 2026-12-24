//! The first write to each page of a long array of zeros (roadmap 2.58).
//!
//! The system hands out memory that holds zeros and clears a page only when a program first uses
//! it. Linux gives a page that a program reads before it writes there, as `result[i, j] += x`
//! does, one page of zeros that all share. The write then puts another in its place, for which
//! every other thread has to stop. An array with pages of 2 MiB has few of them, so this costs
//! little. One with small pages, which `scattered` tells, has 32,768 in 128 MiB.
//!
//! Milliseconds on four cores, for a `prange` loop that adds four times to each place of a new
//! array of 4096 by 4096 `f64`, one that writes each place once, and `Background2D` of an image
//! of that size:
//!
//! | First use of the pages | Adding | Writing | `Background2D` |
//! | --- | --- | --- | --- |
//! | By the loop | 502 | 14 | 1,750 |
//! | Here, one write to each, on every core | 20 | 17 | 600 |
//! | The same on one core | 40 | 35 | 790 |
//! | By zeros written everywhere, as in 0.5.0 | 42 | 39 | 840 |
//!
//! With large pages these loops are faster still, but loops down the columns of such an array then
//! slow down, which is why it has small ones. The price is that the array takes all its memory
//! when it is made.

use super::linux::{PAGE, SCATTERED, scattered};
use crate::parallel::run;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicPtr, Ordering};

/// The bytes that one core clears at a time: 1 MiB, which divides the size of every such array.
/// Pages far from each other are handed out without waiting.
const SHARE: usize = SCATTERED;

/// Writes a zero into each page of the array of zeros of `size` bytes at `array` when it is a long
/// one with small pages, so that a loop finds pages of its own there. The array may hold single
/// bytes too.
///
/// Cost: 9 ms for 128 MiB on four cores and 30 on one, nearly all of it the system's, which clears
/// each page. Inside a `prange` loop the calling thread does it alone.
///
/// # Safety
///
/// `array` points at `size` bytes that are all zero and that nothing else refers to.
#[allow(unsafe_code, reason = "writes into a new array")]
pub(crate) unsafe fn touch(array: NonNull<u8>, size: usize) {
    if !scattered(size) {
        return;
    }
    let start = AtomicPtr::new(array.as_ptr());
    run(i64::try_from(size / SHARE).unwrap_or(i64::MAX), &|chunk| {
        let start = start.load(Ordering::Relaxed);
        for share in chunk.start..chunk.end {
            let first = usize::try_from(share).unwrap_or(0) * SHARE;
            for place in (first..first + SHARE).step_by(PAGE) {
                // SAFETY: `place` is less than `size`, and the caller guarantees that many bytes,
                // which no other chunk writes. The write is volatile because the compiler may know
                // that the byte is zero already.
                unsafe { start.wrapping_add(place).write_volatile(0) }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{allocate_zeroed, array_layout, deallocate};

    /// A loop that reads each place of a long array of zeros before it writes there asks the
    /// system for no page, for numbers and for `bool`s.
    #[test]
    fn a_long_array_of_zeros_has_its_pages_at_once() {
        // The page faults of this thread so far that needed no disk, from the system's own count.
        // The name in parentheses may hold spaces; the count is the eighth value after it.
        let faults = || -> usize {
            let line = std::fs::read_to_string("/proc/thread-self/stat").unwrap();
            let (_, rest) = line.rsplit_once(')').unwrap();
            rest.split_whitespace().nth(7).unwrap().parse().unwrap()
        };
        for align in [1, 8] {
            // A size of its own, so no other test takes the block.
            let layout = array_layout(1, 37 << 20, align).unwrap();
            assert!(scattered(layout.size()));
            let array = allocate_zeroed(layout).unwrap();
            // SAFETY: the allocation has the layout's size and holds zeros, and nothing else refers
            // to it.
            #[allow(unsafe_code, reason = "views the array under test as a slice")]
            let bytes = unsafe { std::slice::from_raw_parts_mut(array.as_ptr(), layout.size()) };
            let before = faults();
            for page in bytes.chunks_mut(PAGE) {
                assert_eq!(std::hint::black_box(&*page)[0], 0);
                page[0] = 1;
            }
            let asked = faults() - before;
            assert!(asked < 100, "{asked} page faults");
            // SAFETY: the array came from this layout and is freed once.
            #[allow(unsafe_code, reason = "frees the array under test")]
            unsafe {
                deallocate(array, layout);
            }
        }
    }
}
