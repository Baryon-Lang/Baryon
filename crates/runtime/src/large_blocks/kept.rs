//! Freed blocks kept for the next array of the same size (roadmap 2.33).
//!
//! The system finds and clears the pages of a new block as they are first written, those of 4
//! KiB one by one: for a 2048 by 2048 array of `f64` that was 7 of the 10 ms that a copy takes.
//! An array whose size 1 MiB divides has such pages when it is longer than 32 MiB, and the most
//! common image sizes are such arrays. A program that makes one on each pass of a loop pays it
//! each time, so the last blocks freed wait here and the next array of exactly that size takes
//! one. 300 radial profiles of a 2048 by 2048 image took 1.4 s instead of 2.7.
//!
//! **Which blocks.** Those of more than 32 MiB. A smaller one glibc serves from memory it keeps
//! itself, once a block of that size has been freed: keeping those here too left it mapping every
//! block above 128 KiB anew, and growing a list to a million integers took a fifth longer.
//!
//! **What it costs.** At most [`MOST`] bytes stay with the program after its arrays are freed.
//! `Array.zeros` never uses one: clearing it whole takes 3 ms for 32 MiB, and a program often
//! writes only a few places of such an array. Finding the sources of an image took 1.3 times as
//! long.
//!
//! **Why not a setting of the C library.** glibc's `mallopt` can keep blocks of any size. It was
//! measured: arrays of other sizes, with pages of 2 MiB, gained nothing, and zeros written
//! in part took 2.8 times as long, since `calloc` then clears them whole.

use super::linux::stepped;
use std::alloc::Layout;
use std::alloc::{GlobalAlloc, System};
use std::sync::PoisonError;
use std::sync::atomic::AtomicPtr;
// A race-check build uses POSIX thread locks, which Helgrind follows (`parallel/pthread.rs`): the
// lock is what orders one thread's last write to a block before the next thread's first.
#[cfg(feature = "race-check")]
use crate::parallel::pthread::Mutex;
#[cfg(not(feature = "race-check"))]
use std::sync::Mutex;

/// The most bytes kept, 256 MiB: seven 2048 by 2048 arrays of `f64`, or one of 4096 by 4096.
pub(super) const MOST: usize = 256 << 20;

/// The largest block glibc keeps itself, `DEFAULT_MMAP_THRESHOLD_MAX` in its source.
const KEPT_BY_THE_SYSTEM: usize = 32 << 20;

/// A freed block.
struct Kept {
    /// Its address, from [`System`]; atomic only so that another thread may take it.
    block: AtomicPtr<u8>,
    /// The layout it was asked for with.
    whole: Layout,
}

impl Kept {
    /// Gives the block back to the system.
    fn free(self) {
        // SAFETY: the block came from `System` with this layout, `keep` took it over from the
        // array that was freed, and `self` is the only place that knows it.
        #[allow(unsafe_code, reason = "frees memory through the system allocator")]
        unsafe {
            System.dealloc(self.block.into_inner(), self.whole);
        }
    }
}

/// Blocks kept, the longest first. Which array gets which block changes no result.
struct Store(Vec<Kept>);

impl Store {
    /// Takes out the block of the layout `whole` that was freed last, whose bytes the cache may
    /// still hold.
    fn take(&mut self, whole: Layout) -> Option<*mut u8> {
        let index = self.0.iter().rposition(|one| one.whole == whole)?;
        Some(self.0.remove(index).block.into_inner())
    }

    /// Adds `new`, and frees the blocks kept longest when they pass [`MOST`] bytes.
    fn keep(&mut self, new: Kept) {
        self.0.push(new);
        while self.bytes() > MOST {
            self.0.remove(0).free();
        }
    }

    /// The bytes kept.
    fn bytes(&self) -> usize {
        self.0.iter().map(|one| one.whole.size()).sum()
    }
}

/// The blocks the process keeps.
static KEPT: Mutex<Store> = Mutex::new(Store(Vec::new()));

/// A kept block of the layout `whole`, now the caller's, with whatever its last array left in it;
/// or `None`.
pub(super) fn take(whole: Layout) -> Option<*mut u8> {
    KEPT.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take(whole)
}

/// Keeps `block`, that of an array of `size` bytes, or frees it when such an array gains nothing
/// from it or the block is too small or too large.
///
/// # Safety
///
/// `block` came from [`System`] with the layout `whole`, and nothing uses it any more.
#[allow(
    unsafe_code,
    reason = "takes over a block from the array that is freed"
)]
pub(super) unsafe fn keep(block: *mut u8, whole: Layout, size: usize) {
    let new = Kept {
        block: AtomicPtr::new(block),
        whole,
    };
    if stepped(size) && whole.size() > KEPT_BY_THE_SYSTEM && whole.size() <= MOST {
        KEPT.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .keep(new);
    } else {
        new.free();
    }
}

/// Frees every kept block, for a request the system has no memory for otherwise. Whether there
/// were any.
pub(crate) fn release() -> bool {
    let kept = std::mem::take(&mut KEPT.lock().unwrap_or_else(PoisonError::into_inner).0);
    let any = !kept.is_empty();
    kept.into_iter().for_each(Kept::free);
    any
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    /// A new block of `size` bytes.
    fn block(size: usize) -> Kept {
        let whole = Layout::from_size_align(size, 8).unwrap();
        // SAFETY: the size is not zero.
        #[allow(unsafe_code, reason = "makes the block under test")]
        let block = AtomicPtr::new(unsafe { System.alloc(whole) });
        Kept { block, whole }
    }

    #[test]
    fn a_block_serves_one_array_of_its_own_size() {
        let mut store = Store(Vec::new());
        let (first, second) = (block(4000), block(4000));
        let (whole, last) = (first.whole, second.block.load(Ordering::Relaxed));
        store.keep(first);
        store.keep(second);
        assert_eq!(store.take(Layout::from_size_align(3992, 8).unwrap()), None);
        let taken = store.take(whole).unwrap();
        assert_eq!(taken, last);
        store.keep(Kept {
            block: AtomicPtr::new(taken),
            whole,
        });
        assert_eq!(store.0.len(), 2);
        store.0.drain(..).for_each(Kept::free);
        assert_eq!(store.take(whole), None);
    }

    /// The blocks are never written, so they take addresses and no memory.
    #[test]
    fn the_oldest_blocks_go_first_when_there_are_too_many() {
        let mut store = Store(Vec::new());
        store.keep(block(1000));
        store.keep(block(MOST - 3000));
        store.keep(block(2000));
        assert_eq!(store.0.len(), 3);
        assert_eq!(store.bytes(), MOST);
        store.keep(block(3000));
        let sizes: Vec<_> = store.0.iter().map(|one| one.whole.size()).collect();
        assert_eq!(sizes, [2000, 3000]);
        store.0.drain(..).for_each(Kept::free);
    }
}
