//! Memory for the report of calls that went too deep, apart from the program's.
//!
//! The report is written in a signal handler, which can interrupt `malloc` while it holds its lock
//! or is half way through a change. So from then on Rust's allocator takes memory from a region of
//! its own, in order, and frees none: the process is about to end.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// The address space held for the report, in bytes: some million calls and their text. Only what
/// is used takes memory.
pub(super) const SIZE: usize = 4 << 30;

/// The allocator of the runtime's own values: the system's, and the reserve while calls that went
/// too deep are reported. Arrays, lists and text of the program take theirs from
/// [`memory`](crate::memory), which asks the system.
pub(super) struct Reserve;

/// The runtime's allocator.
#[global_allocator]
static ALLOCATOR: Reserve = Reserve;

/// Whether the reserve is in use.
static OPEN: AtomicBool = AtomicBool::new(false);
/// The address of the reserve's next free byte.
static NEXT: AtomicUsize = AtomicUsize::new(0);
/// The address the reserve ends at.
static LAST: AtomicUsize = AtomicUsize::new(0);

impl Reserve {
    /// Takes every allocation from the [`SIZE`] bytes at `start` from now on.
    pub(super) fn open(start: usize) {
        NEXT.store(start, Ordering::Relaxed);
        LAST.store(start + SIZE, Ordering::Relaxed);
        OPEN.store(true, Ordering::Release);
    }

    /// Room for `layout` in the reserve, or null when it is used up.
    fn take(layout: Layout) -> *mut u8 {
        // Room to move up to the alignment, whatever the address other threads leave.
        let bytes = layout.size() + layout.align();
        let start = NEXT.fetch_add(bytes, Ordering::Relaxed);
        if start + bytes > LAST.load(Ordering::Relaxed) {
            return std::ptr::null_mut();
        }
        std::ptr::with_exposed_provenance_mut(start.next_multiple_of(layout.align()))
    }
}

// SAFETY: every method hands on to `System` until the reserve opens. After that each allocation
// is a part of the reserve no other has, and nothing is freed, so no address of one allocator
// reaches the other.
unsafe impl GlobalAlloc for Reserve {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if OPEN.load(Ordering::Acquire) {
            return Self::take(layout);
        }
        // SAFETY: the caller's promise, passed on.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        if !OPEN.load(Ordering::Acquire) {
            // SAFETY: the caller's promise, passed on: the reserve never opened, so the memory is
            // the system's.
            unsafe { System.dealloc(pointer, layout) }
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if OPEN.load(Ordering::Acquire) {
            // The system gives out zeroed pages, and no part of the reserve is used twice.
            return Self::take(layout);
        }
        // SAFETY: the caller's promise, passed on.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if !OPEN.load(Ordering::Acquire) {
            // SAFETY: the caller's promise, passed on: the memory is the system's.
            return unsafe { System.realloc(pointer, layout, size) };
        }
        let Ok(wanted) = Layout::from_size_align(size, layout.align()) else {
            return std::ptr::null_mut();
        };
        let moved = Self::take(wanted);
        if !moved.is_null() {
            // SAFETY: both are valid for the shorter length and are apart: `moved` is new.
            unsafe { moved.copy_from_nonoverlapping(pointer, layout.size().min(size)) };
        }
        moved
    }
}
