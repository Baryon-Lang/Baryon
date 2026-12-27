//! The first write to each small page of a new array of zeros (roadmap 2.58 and 2.59).
//!
//! The system hands out memory that holds zeros and clears a page only when a program first uses
//! it. Linux gives a page that a program reads before it writes there, as `result[i, j] += x`
//! does, one page of zeros that all share. The write then puts another in its place, for which
//! every other thread has to stop. An array with pages of 2 MiB has few of them, so this costs
//! little. One with small pages has 32,768 in 128 MiB.
//!
//! Small pages are all those of an array that `scattered` tells, of one too short to ask for large
//! pages, and of any where Linux is set to give none. In other arrays they are those before the
//! first and after the last large page, up to 4 MiB in all.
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
//! The same loop with one addition, in the first pass of a program, for arrays of `n` by `n` `f64`:
//!
//! | n | By the loop | Here | In 0.5.0 |
//! | --- | --- | --- | --- |
//! | 580 | 11.1 | 0.5 | 0.8 |
//! | 700 | 15.8 | 0.6 | 1.1 |
//! | 1000 | 9.2 | 1.4 | 2.1 |
//! | 2048 | 13.1 | 4.9 | 8.9 |
//! | 4000 | 21.7 | 21.6 | 38.7 |
//! | 4000, no large pages | 463 | 18 | 35 |
//!
//! With large pages these loops are faster still, but loops down the columns of such an array then
//! slow down, which is why it has small ones. The price is that small pages take their memory when
//! the array is made, however little of it the program writes.

use super::linux::{LARGE, PAGE, SCATTERED, scattered};
use crate::parallel::run;
use std::ops::Range;
use std::ptr::NonNull;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, Ordering};

/// The bytes that one core clears at a time: 1 MiB. Pages far from each other are handed out
/// without waiting.
const SHARE: usize = SCATTERED;

/// The size and the alignment of a large page.
const LARGE_PAGE: usize = 2 << 20;

/// Writes a zero into each small page of the array of zeros of `size` bytes at `array`, so that a
/// loop finds pages of its own there. The array may hold single bytes too.
///
/// Cost: 9 ms for 128 MiB of small pages on four cores and 30 on one, nearly all of it the
/// system's, which clears each page; at most 1 ms for an array with large pages. Inside a `prange`
/// loop the calling thread does it alone.
///
/// # Safety
///
/// `array` points at `size` bytes that are all zero and that nothing else refers to.
#[allow(unsafe_code, reason = "writes into a new array")]
pub(crate) unsafe fn touch(array: NonNull<u8>, size: usize) {
    let start = AtomicPtr::new(array.as_ptr());
    for part in small_pages(array.addr().get(), size, asks(size)) {
        let shares = i64::try_from(part.len().div_ceil(SHARE)).unwrap_or(i64::MAX);
        run(shares, &|chunk| {
            let start = start.load(Ordering::Relaxed);
            for share in chunk.start..chunk.end {
                let first = part.start + usize::try_from(share).unwrap_or(0) * SHARE;
                for place in (first..part.end.min(first + SHARE)).step_by(PAGE) {
                    // SAFETY: `place` is less than `size`, and the caller guarantees that many
                    // bytes, which no other chunk writes. The write is volatile because the
                    // compiler may know that the byte is zero already.
                    unsafe { start.wrapping_add(place).write_volatile(0) }
                }
            }
        });
    }
}

/// Whether an array of `size` bytes asks for large pages on a Linux that gives them.
fn asks(size: usize) -> bool {
    size >= LARGE && !scattered(size) && large_pages()
}

/// The bytes that lie in small pages, of an array of `size` bytes at `address`: those before the
/// first and after the last large page if the array `asked` for such pages, else all.
fn small_pages(address: usize, size: usize, asked: bool) -> [Range<usize>; 2] {
    let first = address.next_multiple_of(LARGE_PAGE) - address;
    let end = (address + size) % LARGE_PAGE;
    if asked && first + end < size {
        [0..first, size - end..size]
    } else {
        [0..size, size..size]
    }
}

/// Whether Linux gives large pages to a program that asks for them, which its settings say. They
/// are read once.
pub(crate) fn large_pages() -> bool {
    static GIVEN: OnceLock<bool> = OnceLock::new();
    *GIVEN.get_or_init(|| {
        std::fs::read_to_string("/sys/kernel/mm/transparent_hugepage/enabled")
            .is_ok_and(|choices| !choices.contains("[never]"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{allocate_zeroed, array_layout, deallocate};

    /// The large pages are the ones that lie wholly in the array.
    #[test]
    fn small_pages_are_those_around_the_large_ones() {
        let page = LARGE_PAGE;
        let small = |address, size| small_pages(address, size, true);
        assert_eq!(small(page, 3 * page), [0..0, 3 * page..3 * page]);
        assert_eq!(
            small(page + 64, 2 * page),
            [0..page - 64, 2 * page - 64..2 * page]
        );
        assert_eq!(small(page - 64, page + 65), [0..64, page + 64..page + 65]);
        // No large page fits.
        assert_eq!(small(page + 64, page), [0..page, page..page]);
        assert_eq!(
            small_pages(page, 3 * page, false),
            [0..3 * page, 3 * page..3 * page]
        );
    }

    /// A loop that reads each place of an array of zeros before it writes there asks the system for
    /// no small page, for numbers and for `bool`s: of a long array with small pages, one too short
    /// for large pages, and one with both. Of the last, only the small pages are looked at: where no
    /// 2 MiB of memory lie together, Linux gives small pages in place of a large one.
    #[test]
    fn an_array_of_zeros_has_its_small_pages_at_once() {
        // The page faults of this thread so far that needed no disk, from the system's own count.
        // The name in parentheses may hold spaces; the count is the eighth value after it.
        let faults = || -> usize {
            let line = std::fs::read_to_string("/proc/thread-self/stat").unwrap();
            let (_, rest) = line.rsplit_once(')').unwrap();
            rest.split_whitespace().nth(7).unwrap().parse().unwrap()
        };
        // Sizes of their own, so no other test takes the block.
        let sizes = [37 << 20, (3 << 20) + 8, (9 << 20) + 8];
        assert!(scattered(sizes[0]));
        for (size, align) in sizes.into_iter().flat_map(|size| [(size, 1), (size, 8)]) {
            let layout = array_layout(1, size, align).unwrap();
            let array = allocate_zeroed(layout).unwrap();
            // SAFETY: the allocation has the layout's size and holds zeros, and nothing else refers
            // to it.
            #[allow(unsafe_code, reason = "views the array under test as a slice")]
            let bytes = unsafe { std::slice::from_raw_parts_mut(array.as_ptr(), layout.size()) };
            let parts = small_pages(array.addr().get(), size, asks(size));
            let before = faults();
            for part in parts {
                for page in bytes[part].chunks_mut(PAGE) {
                    assert_eq!(std::hint::black_box(&*page)[0], 0);
                    page[0] = 1;
                }
            }
            let asked = faults() - before;
            assert!(asked < 100, "{asked} page faults for {size} bytes");
            // SAFETY: the array came from this layout and is freed once.
            #[allow(unsafe_code, reason = "frees the array under test")]
            unsafe {
                deallocate(array, layout);
            }
        }
    }
}
