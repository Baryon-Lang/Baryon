//! The sizes from which glibc gives freed memory back to Linux (roadmap 2.51).
//!
//! glibc asks Linux for a block of 128 KiB or more of its own and gives it back when it is freed,
//! and it gives back the end of its other memory whenever 128 KiB there are free. The next array
//! then gets empty pages, which Linux finds and clears one by one as they are first written. For
//! a loop that adds and multiplies arrays of 300 by 300 `f64` that is two thirds of its time.
//! glibc raises both limits by itself when a program frees a block of its own, to the size of
//! that block and to twice that size, but arrays of a similar size to it still pass the second:
//! `a @ b` of 250 by 250 took 0.28 or 0.36 ms, by which small block happened to lie at the end.
//!
//! Arrays below 128 KiB pass the second too, several together: a loop over four of 100 by 100 took
//! 12 us a pass, and 5 once a larger array had been made and freed.
//!
//! So the first array of 16 KiB or more lets glibc raise them at once, to [`KEPT`] and twice that,
//! by freeing one block of that size, whose pages are never touched. The cost is two calls of the
//! system, once.
//!
//! **What stays with the program.** With the limits alone, all of it could: one small block at the
//! end keeps everything before it, so 200 freed arrays of 1 to 4 MiB could hold 500 MB. So the
//! bytes in use by such arrays are counted, and when they have fallen by [`KEPT_FREE`] from their
//! highest, glibc is asked to give back every page that is free, wherever it lies.
//!
//! It asks Linux about every free block of a page or more then, those it gave back before
//! included, which takes 40 ms after a program has freed 100,000 texts between others. Doing so
//! each time some number of bytes had been freed made a loop over a few small arrays 20 times as
//! slow in such a program. The bytes in use by such a loop hardly fall, so it never asks. A loop
//! that makes and frees a list of 80 MB of arrays does each time, so after each time it took long
//! ([`LONG`]) the bytes in use have to fall twice as far.
//!
//! `mallopt` would set the same limits, but from then on glibc no longer raises them for larger
//! blocks, which slowed a program that writes only a part of its zeros (`kept.rs`).

use super::KEPT;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::{Duration, Instant};

/// How far the bytes in use fall before the free pages go back to Linux: the most that freed arrays
/// keep from other programs.
const KEPT_FREE: isize = 64 << 20;

/// Whether a thread has raised the limits. They belong to the whole process, as this does; two
/// threads that raise them at once do no harm.
static RAISED: AtomicBool = AtomicBool::new(false);

/// Raises glibc's limits, on the first call.
pub(crate) fn raise() {
    if RAISED.load(Ordering::Relaxed) || RAISED.swap(true, Ordering::Relaxed) {
        return;
    }
    let layout = Layout::new::<[u64; KEPT / size_of::<u64>()]>();
    // SAFETY: the layout has `KEPT` bytes, which are not none. `black_box` keeps the compiler from
    // leaving out a block that nothing uses.
    #[allow(unsafe_code, reason = "asks the system allocator for a block")]
    let block = black_box(unsafe { System.alloc(layout) });
    if !block.is_null() {
        // SAFETY: the block came from `System` with this layout, and nothing uses it.
        #[allow(unsafe_code, reason = "frees the block")]
        unsafe {
            System.dealloc(block, layout);
        }
    }
}

/// How many bytes the block of an array is longer than the array: about 0.62 of a page of 4 KiB, a
/// multiple of 64.
const GAP: usize = 40 * 64;

/// The block to ask glibc for to hold an array of `layout`, of 128 KiB or more: longer by [`GAP`],
/// so that arrays that follow each other in memory start at different places in their pages.
///
/// A processor that reads an address just after a write to one with the same lower 12 bits takes
/// them for the same, and waits. Two arrays of 64 by 64 by 64 `f64` lay 2 MiB and 16 bytes apart,
/// so a stencil that writes `out[i]` and then reads `u[i + 2]` waited at every element, and
/// `docs/examples/heat_equation.byn` took 1.12 times as long. Multiples of 0.62 of a page stay
/// far from each other for as many arrays as a loop uses. An array of single bytes gets a block of
/// just its size, since one that grew has it (`memory::resize`).
pub(crate) fn apart(layout: Layout) -> Layout {
    if layout.align() == 1 {
        return layout;
    }
    let longer = layout.size().checked_add(GAP);
    longer
        .and_then(|size| Layout::from_size_align(size, layout.align()).ok())
        .unwrap_or(layout)
}

/// The bytes in use by arrays of 128 KiB or more in glibc's blocks. Only its falls matter. A text
/// that grew by `text += piece` is not counted as it grows, since that would double the time of
/// each addition, only when it is freed: 64 MiB of such texts give the free pages back once.
static IN_USE: AtomicIsize = AtomicIsize::new(0);

/// The most there were [`IN_USE`] since the free pages last went back.
static HIGHEST: AtomicIsize = AtomicIsize::new(0);

/// How far the bytes in use must fall before the next trim: [`KEPT_FREE`], twice as far after each
/// trim that took longer than [`LONG`].
static LIMIT: AtomicIsize = AtomicIsize::new(KEPT_FREE);

/// The time from which a trim is long beside filling the arrays that were freed: giving back 64 MiB
/// takes about 1 ms where few other blocks are free.
const LONG: Duration = Duration::from_millis(5);

/// Counts `size` more bytes in use.
pub(super) fn taken(size: usize) {
    let size = size.cast_signed();
    let in_use = IN_USE.fetch_add(size, Ordering::Relaxed) + size;
    if in_use > HIGHEST.load(Ordering::Relaxed) {
        HIGHEST.fetch_max(in_use, Ordering::Relaxed);
    }
}

/// Counts `size` fewer bytes in use, and gives every free page back to Linux when they have fallen
/// far enough. Threads that count at once may give them back twice, or a little later.
pub(crate) fn freed(size: usize) {
    let size = size.cast_signed();
    let in_use = IN_USE.fetch_sub(size, Ordering::Relaxed) - size;
    let limit = LIMIT.load(Ordering::Relaxed);
    if HIGHEST.load(Ordering::Relaxed) - in_use >= limit {
        HIGHEST.store(in_use, Ordering::Relaxed);
        let began = Instant::now();
        trim();
        if began.elapsed() > LONG {
            LIMIT.store(limit.saturating_mul(2), Ordering::Relaxed);
        }
    }
}

/// Has glibc give back every page of memory that is free.
#[cfg(target_env = "gnu")]
fn trim() {
    #[allow(unsafe_code, reason = "declares a function of the C library")]
    unsafe extern "C" {
        /// `malloc_trim(3)`.
        fn malloc_trim(kept_at_the_end: usize) -> i32;
    }
    // SAFETY: the function may be called at any time and touches only free memory.
    #[allow(unsafe_code, reason = "calls the C library")]
    unsafe {
        malloc_trim(0);
    }
}

/// Another C library has no such limits.
#[cfg(not(target_env = "gnu"))]
fn trim() {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::array_layout;

    #[test]
    fn a_block_is_longer_than_its_array_unless_it_holds_single_bytes() {
        let numbers = array_layout(1, 2 << 20, 8).unwrap();
        assert_eq!(apart(numbers).size(), (2 << 20) + GAP);
        assert_eq!(apart(numbers).align(), 8);
        let text = array_layout(1, 2 << 20, 1).unwrap();
        assert_eq!(apart(text), text);
        // One that leaves no room for the gap, which the system refuses by itself.
        let whole = Layout::from_size_align(isize::MAX.unsigned_abs() & !7, 8).unwrap();
        assert_eq!(apart(whole), whole);
    }
}
