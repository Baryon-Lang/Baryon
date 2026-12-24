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
//! So the first array of 128 KiB or more lets glibc raise them at once, to [`KEPT`] and twice that,
//! by freeing one block of that size, whose pages are never touched. The cost is two calls of the
//! system, once.
//!
//! **What stays with the program.** With the limits alone, all of it could: one small block at the
//! end keeps everything before it, so 200 freed arrays of 1 to 4 MiB could hold 500 MB. Each time
//! arrays of [`BETWEEN_TRIMS`] bytes in all have been freed, glibc is asked to give back every page
//! that is free, wherever it lies. That is also the most that waits for it. A loop then fills the
//! few arrays it uses anew once in 64 MiB, which no measurement shows.
//!
//! `mallopt` would set the same limits, but from then on glibc no longer raises them for larger
//! blocks, which slowed a program that writes only a part of its zeros (`kept.rs`).

use super::KEPT;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// How many bytes of arrays are freed before the free pages go back to Linux.
const BETWEEN_TRIMS: usize = 64 << 20;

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

/// The bytes of arrays freed since the free pages last went back to Linux, by every thread.
static FREED: AtomicUsize = AtomicUsize::new(0);

/// Counts an array of `size` bytes that was just freed, and gives every free page back to Linux
/// when it is time.
pub(crate) fn freed(size: usize) {
    if FREED.fetch_add(size, Ordering::Relaxed) + size < BETWEEN_TRIMS {
        return;
    }
    FREED.store(0, Ordering::Relaxed);
    trim();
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
