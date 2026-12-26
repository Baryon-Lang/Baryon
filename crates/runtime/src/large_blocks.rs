//! Where a large array starts in its block of memory, and the size of its pages, on Linux
//! (roadmap 2.27).
//!
//! A processor finds a value in its cache by the lower digits of its address, and each such place
//! holds only 8 to 16 values. Two habits of large arrays fill a few of those places over and over
//! while the rest of the cache stands empty:
//!
//! - **Equal starts.** The system allocator starts every large block at the same distance from a
//!   2 MiB boundary, so element `i` of one array has the place of element `i` of all the others.
//!   Here each block starts its array 8,256 bytes further than the last one did.
//! - **Steps of a large power of two within one array**, as down a column of a 4096 by 4096 array.
//!   With pages of 4 KiB the system scatters the array over memory, which spreads the places; a
//!   2 MiB page keeps them. So an array of more than 32 MiB whose size a large power of two divides
//!   keeps small pages, and the others ask for large ones, which are filled and found faster.
//!
//! Measured on a 2.3 GHz Xeon with 2 MiB of cache a core, in seconds, or milliseconds for the last
//! two:
//!
//! | Program | Before large pages | Large pages for all | This |
//! | --- | --- | --- | --- |
//! | `bench/kernels/fft`, a million points | 0.92 | 1.07 | 0.66 |
//! | Transposing 8192 by 8192 `f64` | 1.75 | 2.45 | 1.77 |
//! | Adding up the columns of 4000 by 4000 `f64` | 139 | 38 | 38 |
//! | Transposing 4000 by 4000 `f64` | 134 | 81 | 81 |
//!
//! Up to 32 MiB the second habit costs less than small pages do (roadmap 2.46). Several threads
//! that fill neighbouring rows of an array are given its small pages one at a time, 158,000
//! requests for 20 arrays of 2048 by 2048 where one thread made 42,000, since Linux then no
//! longer hands out four at once. In milliseconds, on four cores but for the two loops on one:
//!
//! | Program | Small pages | Large pages |
//! | --- | --- | --- |
//! | `Background2D` of 2048 by 2048 | 341 | 124 |
//! | Filling a new 2048 by 2048 array of zeros | 4.7 | 3.6 |
//! | Transposing 2048 by 2048 | 31 | 29 |
//! | Adding three rows of 2048 by 2048, column by column | 67 | 39 |
//! | The same of 4096 by 4096 | 289 | 406 |
//!
//! The price is memory for an array of zeros of such a size that a program writes only in part:
//! each write brings in 2 MiB where it brought in 4 KiB, as in arrays of every other size.
//!
//! An array of zeros is written to once in each of its small pages when it is made
//! (`large_blocks/zeros.rs`), so that threads that add into it do not wait for each other.
//!
//! An array of single bytes is left where the system puts it, and only asks for its pages: a text is
//! one, and a text the runtime built, or that `text += piece` grew with the system's `realloc`
//! (roadmap 1.13.37), lies in a block of its own that `place` never saw.
//!
//! The blocks of arrays of 32 MiB or more whose size 1 MiB divides are kept for the next array
//! of their size (`large_blocks/kept.rs`), since new pages take long to fill, unless it is one
//! of zeros.
//!
//! Arrays of up to 2.5 MiB get the memory of freed ones from glibc, whose limits are raised for it
//! by the first of 16 KiB or more (`large_blocks/limits.rs`).
//!
//! An array of 64 MiB or more that does not fit in memory lies in a file when the program or the
//! person running it allows it (`large_blocks/disk.rs`, roadmap 4.8.105).
//!
//! macOS has pages of 16 KiB and offers no choice, so blocks there are the system allocator's own.

#[cfg(target_os = "linux")]
mod disk;
#[cfg(target_os = "linux")]
mod kept;
#[cfg(target_os = "linux")]
mod limits;
#[cfg(target_os = "linux")]
mod zeros;

use std::alloc::Layout;
use std::ptr::NonNull;

#[cfg(target_os = "linux")]
pub(crate) use disk::{
    allocate as on_disk, allow as allow_disk, free as free_on_disk, in_memory, start as start_disk,
};
#[cfg(not(target_os = "linux"))]
pub(crate) use elsewhere::{
    allocate, allow_disk, apart, deallocate, free_on_disk, freed, in_memory, on_disk, plain, raise,
    release, start_disk, touch, whole,
};
#[cfg(target_os = "linux")]
pub(crate) use kept::release;
#[cfg(target_os = "linux")]
pub(crate) use limits::{apart, freed, raise};
#[cfg(target_os = "linux")]
pub(crate) use linux::{allocate, deallocate, plain, whole};
#[cfg(feature = "race-check")]
pub(crate) use zeros::large_pages;
#[cfg(target_os = "linux")]
pub(crate) use zeros::touch;

/// The size from which an allocation calls [`raise`]: 16 KiB, so that a loop over eight or more
/// arrays of that size, or over four of 100 by 100 `f64`, keeps their memory. The `memory` module
/// compares with it before it calls anything here, so a smaller allocation pays one comparison.
pub(crate) const SMALL: usize = 16 << 10;

/// The size from which glibc asks Linux for a block of its own, until [`raise`] is called.
pub(crate) const MAPPED: usize = 128 << 10;

/// The size from which an array may lie on disk: 64 MiB. Smaller ones are many, and each file costs
/// a few calls of the system.
pub(crate) const LONG: usize = 64 << 20;

/// The size of the largest array that gets the memory of a freed one from glibc: 2.5 MiB, which
/// holds an image of 570 by 570 `f64`.
///
/// With 4 MiB, turning an image of 700 by 700 pixels takes 31 ms on four cores and not 25, and its
/// Fourier transform 4.5 and not 3.9: Linux finds pages for a new array faster on every core than
/// one core fills an old one with zeros. With 1 MiB, images of 512 by 512 gain nothing.
pub(crate) const KEPT: usize = 5 << 19;

/// The blocks of Linux.
#[cfg(target_os = "linux")]
mod linux {
    use super::{Layout, NonNull, kept};
    use std::alloc::{GlobalAlloc, System};
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// The smallest array placed here: 4 MiB, from which `NumPy` asks for large pages too. A
    /// smaller one holds few or none.
    pub(super) const LARGE: usize = 4 << 20;

    /// How much further each array starts than the one before: two small pages and one line of
    /// the cache, so both the first and the second cache find it in another place. Steps from
    /// 4,160 to 36,928 bytes, each a multiple of 4,096 and 64 more, measured within 5% of it.
    pub(super) const STEP: usize = 2 * 4096 + LINE;

    /// How many starts there are before the first is used again. They take 256 KiB of addresses,
    /// and no memory, since the bytes before an array are never written.
    pub(super) const STARTS: usize = 32;

    /// A line of the cache, the alignment of every array placed here.
    pub(super) const LINE: usize = 64;

    /// The smallest page of Linux, the one of x86-64. `madvise` takes no address inside one.
    pub(super) const PAGE: usize = 4096;

    /// The power of two that divides the size of an array with small pages: 1 MiB. A 512 by 256
    /// array of `f64` is the smallest that has it.
    pub(super) const SCATTERED: usize = 1 << 20;

    /// The longest array that has large pages whatever divides its size: 32 MiB, a 2048 by 2048
    /// image of `f64` (roadmap 2.46).
    const LONG: usize = 32 << 20;

    /// The number of arrays placed so far, which picks the next start. It moves an array in memory
    /// and changes no result.
    static PLACED: AtomicUsize = AtomicUsize::new(0);

    /// The block to ask the system for to hold an array of `layout`, or `None` when the array is
    /// small, of single bytes, or aligned to more than a line of the cache, and takes a block of
    /// just its size. The answer for one layout is always the same, so freeing an array can ask
    /// again.
    pub(crate) fn whole(layout: Layout) -> Option<Layout> {
        if layout.size() < LARGE || layout.align() == 1 || layout.align() > LINE {
            return None;
        }
        // One line to start the array at a multiple of one, and one for the block's own address,
        // which `start` reads. The block asks for no more alignment than `malloc` gives, since the
        // system allocator fills one that does with zeros by hand.
        let size = layout.size().checked_add(2 * LINE + STARTS * STEP)?;
        Layout::from_size_align(size, align_of::<usize>()).ok()
    }

    /// Whether a large power of two divides `size`, the bytes of an array.
    pub(super) const fn stepped(size: usize) -> bool {
        size.is_multiple_of(SCATTERED)
    }

    /// Whether an array of `size` bytes keeps small pages: a long one that a large power of two
    /// divides.
    pub(super) const fn scattered(size: usize) -> bool {
        stepped(size) && size > LONG
    }

    /// Memory for an array of `layout`, whose block is `whole`, with every byte zero when `zeroed`:
    /// a kept block of that size, or a new one. Null when the system has none.
    ///
    /// Zeros always take a new block, whose pages the system clears one by one as they are first
    /// used. A kept block would have to be cleared whole, and a program often writes only a few
    /// places of such an array: finding the sources of an image took 1.3 times as long. A kept
    /// block of that size goes back to the system first, which hands its pages on while the cache
    /// still holds them: with others, separating blended sources took 1.2 times as long.
    pub(crate) fn allocate(whole: Layout, layout: Layout, zeroed: bool) -> *mut u8 {
        if let Some(block) = kept::take(whole) {
            if !zeroed {
                return place(block, whole, layout);
            }
            // SAFETY: a kept block came from `System` with the layout `whole`, and `take` gave up
            // the only pointer to it.
            #[allow(unsafe_code, reason = "frees memory through the system allocator")]
            unsafe {
                System.dealloc(block, whole);
            }
        }
        place(system_block(whole, zeroed), whole, layout)
    }

    /// A new block of the layout `whole` from the system, null when it has none.
    fn system_block(whole: Layout, zeroed: bool) -> *mut u8 {
        if zeroed {
            // SAFETY: a whole block is larger than its array, so its size is not zero.
            #[allow(unsafe_code, reason = "calls the system allocator")]
            unsafe {
                System.alloc_zeroed(whole)
            }
        } else {
            // SAFETY: as above.
            #[allow(unsafe_code, reason = "calls the system allocator")]
            unsafe {
                System.alloc(whole)
            }
        }
    }

    /// Frees the array of `layout` at `array`, whose block is `whole`, or keeps its block for the
    /// next array of that size.
    ///
    /// # Safety
    ///
    /// `array` came from [`allocate`] with these layouts and has not been freed since.
    #[allow(unsafe_code, reason = "frees memory through the system allocator")]
    pub(crate) unsafe fn deallocate(array: NonNull<u8>, whole: Layout, layout: Layout) {
        // SAFETY: the caller guarantees that `place` put the array in its block, which is still
        // allocated.
        let block = unsafe { start(array) };
        // SAFETY: the block came from `System` with the layout `whole`, and the caller gives up
        // the only array in it.
        unsafe { kept::keep(block, whole, layout.size()) }
    }

    /// Where the array of `layout` starts in the block at `block`, which the system gave for
    /// `whole`: a pointer aligned to a line, with room for the array after it. Null when `block`
    /// is.
    fn place(block: *mut u8, whole: Layout, layout: Layout) -> *mut u8 {
        if block.is_null() {
            return block;
        }
        if !scattered(layout.size()) {
            advise_large_pages(block, whole.size());
        }
        let start = PLACED.fetch_add(1, Ordering::Relaxed) % STARTS;
        // `whole` has `2 * LINE + STARTS * STEP` bytes more than the array, so the array lies inside
        // the block, and so do the eight bytes before it, which belong to nothing.
        let line = block.addr().next_multiple_of(LINE) - block.addr();
        let array = block.wrapping_add(line + LINE + start * STEP);
        let before = array.wrapping_sub(size_of::<*mut u8>());
        // SAFETY: `before` points at those eight bytes, in a block just allocated.
        #[allow(unsafe_code, reason = "keeps the block's address before the array")]
        unsafe {
            before.cast::<*mut u8>().write_unaligned(block);
        }
        array
    }

    /// The block at `block`, which the system gave for `layout` itself, once it is counted as in use
    /// and a large one of single bytes has asked for its pages. Null when `block` is.
    pub(crate) fn plain(block: *mut u8, layout: Layout) -> *mut u8 {
        if block.is_null() {
            return block;
        }
        super::limits::taken(layout.size());
        let asks = layout.size() >= LARGE && !scattered(layout.size());
        if asks && layout.align() == 1 {
            advise_large_pages(block, layout.size());
        }
        block
    }

    /// The block that `place` put the array at `array` in.
    ///
    /// # Safety
    ///
    /// `array` came from [`place`], and its block is still allocated.
    #[allow(unsafe_code, reason = "reads the block's address before the array")]
    unsafe fn start(array: NonNull<u8>) -> *mut u8 {
        let before = array.as_ptr().wrapping_sub(size_of::<*mut u8>());
        // SAFETY: `place` wrote the block's address there, in the eight bytes before the array.
        unsafe { before.cast::<*mut u8>().read_unaligned() }
    }

    /// Asks Linux to back the block of `bytes` at `block` with 2 MiB pages, as `NumPy` does.
    /// Memory is given to a program a page at a time as it is first written, so a new 32 MB array
    /// takes 16 large pages instead of 8,000 small ones, and copying into it half the time. Only
    /// a hint: on any failure the block keeps its small pages.
    fn advise_large_pages(block: *mut u8, bytes: usize) {
        #[allow(unsafe_code, reason = "declares a function of the C library")]
        unsafe extern "C" {
            /// `madvise(2)`.
            fn madvise(address: *mut u8, length: usize, advice: i32) -> i32;
        }
        /// `MADV_HUGEPAGE`, the same on every architecture Baryon builds for.
        const HUGE_PAGES: i32 = 14;
        let skipped = block.addr().next_multiple_of(PAGE) - block.addr();
        // SAFETY: the range starts at the first page boundary in the block, less than a page in,
        // and ends with the block, so it lies inside memory just allocated. The advice changes
        // neither its contents nor its addresses.
        #[allow(unsafe_code, reason = "calls the C library's madvise")]
        unsafe {
            madvise(block.wrapping_add(skipped), bytes - skipped, HUGE_PAGES);
        }
    }
}

/// The blocks of other systems, which are all the system allocator's own.
#[cfg(not(target_os = "linux"))]
mod elsewhere {
    use super::{Layout, NonNull};
    use crate::panic::Failure;

    /// `None`: macOS moves memory to its own disk space when it runs short.
    pub(crate) fn on_disk(_: Layout) -> Option<Result<NonNull<u8>, Failure<'static>>> {
        None
    }

    /// Nothing, as `on_disk` gives nothing.
    pub(crate) fn in_memory(_: *mut u8, _: Layout) {}

    /// Nothing: a program may allow what the system does anyway.
    #[allow(
        clippy::unnecessary_wraps,
        reason = "has the signature of the Linux function"
    )]
    pub(crate) fn allow_disk(_: &str) -> std::io::Result<()> {
        Ok(())
    }

    /// Nothing: the variable is not read.
    #[allow(
        clippy::unnecessary_wraps,
        reason = "has the signature of the Linux function"
    )]
    pub(crate) fn start_disk() -> Result<(), String> {
        Ok(())
    }

    /// `false`: no array lies on disk.
    ///
    /// # Safety
    ///
    /// None is needed; the signature is that of Linux.
    #[allow(unsafe_code, reason = "has the signature of the Linux function")]
    pub(crate) unsafe fn free_on_disk(_: NonNull<u8>) -> bool {
        false
    }

    /// `None`: every array takes a block of just its size.
    pub(crate) fn whole(_: Layout) -> Option<Layout> {
        None
    }

    /// Nothing: the limits are glibc's.
    pub(crate) fn raise() {}

    /// The layout itself: every block has pages of its own.
    pub(crate) fn apart(layout: Layout) -> Layout {
        layout
    }

    /// Nothing, as for `raise`.
    pub(crate) fn freed(_: usize) {}

    /// Never called, since `whole` gives no block.
    pub(crate) fn allocate(_: Layout, _: Layout, _: bool) -> *mut u8 {
        std::ptr::null_mut()
    }

    /// `false`: no block is kept.
    pub(crate) fn release() -> bool {
        false
    }

    /// The block, whose pages the system chose.
    pub(crate) fn plain(block: *mut u8, _: Layout) -> *mut u8 {
        block
    }

    /// Nothing: the system chose the pages.
    ///
    /// # Safety
    ///
    /// None is needed; the signature is that of Linux.
    #[allow(unsafe_code, reason = "has the signature of the Linux function")]
    pub(crate) unsafe fn touch(_: NonNull<u8>, _: usize) {}

    /// Never called, since `whole` gives no block.
    ///
    /// # Safety
    ///
    /// None is needed; the signature is that of Linux.
    #[allow(unsafe_code, reason = "has the signature of the Linux function")]
    pub(crate) unsafe fn deallocate(_: NonNull<u8>, _: Layout, _: Layout) {}
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::linux::{LARGE, LINE, STARTS, STEP, scattered, stepped, whole};
    use super::{Layout, kept};
    use crate::memory::{allocate, allocate_zeroed, array_layout, deallocate, resize};

    #[test]
    fn only_a_large_array_gets_a_larger_block() {
        let small = array_layout(1, LARGE - 1, 8).unwrap();
        assert_eq!(whole(small), None);
        let large = array_layout(1, LARGE, 8).unwrap();
        let block = whole(large).unwrap();
        assert_eq!(block.size(), LARGE + 2 * LINE + STARTS * STEP);
        assert_eq!(block.align(), 8);
        let bytes = array_layout(1, LARGE, 1).unwrap();
        assert_eq!(whole(bytes), None);
        let page_aligned = array_layout(1, LARGE, 4096).unwrap();
        assert_eq!(whole(page_aligned), None);
        let largest = array_layout(1, isize::MAX.cast_unsigned() - 64, 8).unwrap();
        assert_eq!(whole(largest), None);
    }

    /// A 2048 by 2048 image of `f64` has large pages, and its block is kept for the next one; a
    /// 4096 by 4096 one has small pages, and one of a few more elements large ones.
    #[test]
    fn only_a_long_array_of_a_power_of_two_keeps_small_pages() {
        let image = 2048 * 2048 * 8;
        assert!(stepped(image) && !scattered(image));
        assert!(stepped(4 * image) && scattered(4 * image));
        assert!(!stepped(4 * image + 8) && !scattered(4 * image + 8));
    }

    /// Large arrays that live at once do not overlap, hold what is written to them in every
    /// byte, and are freed, whichever pages they have.
    #[test]
    fn large_arrays_are_aligned_and_apart() {
        for size in [LARGE, LARGE + 24] {
            let layout = array_layout(1, size, 8).unwrap();
            let arrays: Vec<_> = (0..STARTS + 2)
                .map(|_| allocate_zeroed(layout).unwrap())
                .chain([allocate(layout).unwrap()])
                .collect();
            for (array, mark) in arrays.iter().zip(1..) {
                assert_eq!(array.as_ptr().addr() % LINE, 0);
                // SAFETY: the allocation has `size` bytes, and nothing else refers to them.
                #[allow(unsafe_code, reason = "fills the array under test")]
                unsafe {
                    array.as_ptr().write_bytes(mark, size);
                }
            }
            for (array, mark) in arrays.into_iter().zip(1..) {
                // SAFETY: the allocation has `size` bytes, written above.
                #[allow(unsafe_code, reason = "views the array under test as a slice")]
                let bytes = unsafe { std::slice::from_raw_parts(array.as_ptr(), size) };
                assert!(bytes.iter().all(|&byte| byte == mark));
                // SAFETY: the array came from `allocate` or `allocate_zeroed` with this layout and
                // is freed once.
                #[allow(unsafe_code, reason = "frees the array under test")]
                unsafe {
                    deallocate(array, layout);
                }
            }
        }
    }

    /// Whatever the system has no memory for, an array of numbers or of bytes or a longer text,
    /// every kept block goes back to it before the request fails.
    #[test]
    fn kept_blocks_go_back_when_memory_runs_out() {
        // A size of its own, so no other test takes the block.
        let layout = array_layout(1, 35 << 20, 8).unwrap();
        let most = isize::MAX.cast_unsigned() - 64;
        let ask = |align: usize| array_layout(1, most, align).unwrap();
        let requests: [fn(Layout) -> bool; 3] = [
            |layout| allocate(layout).is_err(),
            |layout| allocate_zeroed(layout).is_err(),
            |layout| {
                let text = array_layout(1, 10, 1).unwrap();
                let bytes = allocate(text).unwrap();
                // SAFETY: the ten bytes came from `allocate` with an alignment of 1.
                #[allow(unsafe_code, reason = "grows the text under test")]
                let refused =
                    unsafe { resize(bytes.as_ptr(), 10, layout.size(), layout.size()) }.is_err();
                // SAFETY: a refused request leaves the text as it was.
                #[allow(unsafe_code, reason = "frees the text under test")]
                unsafe {
                    deallocate(bytes, text);
                }
                refused
            },
        ];
        for request in requests {
            for align in [1, 8] {
                let array = allocate(layout).unwrap();
                // SAFETY: the array came from this layout and is freed once.
                #[allow(unsafe_code, reason = "frees the array under test")]
                unsafe {
                    deallocate(array, layout);
                }
                assert!(request(ask(align)));
                assert_eq!(kept::take(whole(layout).unwrap()), None);
            }
        }
    }

    /// An array of zeros holds zeros although a freed block of its size holds other values,
    /// whichever thread freed it, and two arrays alive at once never share a block.
    #[test]
    fn zeros_hold_no_values_of_a_freed_array() {
        // A size of its own, so no other test takes the block.
        let layout = array_layout(1, 33 << 20, 8).unwrap();
        let fill = |zeroed: bool| {
            let array = if zeroed {
                allocate_zeroed(layout)
            } else {
                allocate(layout)
            };
            let array = array.unwrap();
            if !zeroed {
                // SAFETY: the allocation has the layout's size, and nothing else refers to it.
                #[allow(unsafe_code, reason = "clears the array under test")]
                unsafe {
                    array.as_ptr().write_bytes(0, layout.size());
                }
            }
            // SAFETY: as above, and every byte has been written.
            #[allow(unsafe_code, reason = "views the array under test as a slice")]
            let bytes = unsafe { std::slice::from_raw_parts_mut(array.as_ptr(), layout.size()) };
            assert!(bytes.iter().all(|&byte| byte == 0));
            bytes.fill(7);
            array
        };
        for zeroed in [true, false, true, true] {
            std::thread::scope(|threads| {
                threads.spawn(|| {
                    let (first, second) = (fill(zeroed), fill(true));
                    assert_ne!(first, second);
                    for array in [first, second] {
                        // SAFETY: the array came from this layout and is freed once.
                        #[allow(unsafe_code, reason = "frees the array under test")]
                        unsafe {
                            deallocate(array, layout);
                        }
                    }
                });
            });
        }
    }
}
