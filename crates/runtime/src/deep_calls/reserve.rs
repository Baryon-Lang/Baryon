//! Memory for the report of calls that went too deep, apart from the program's.
//!
//! The report is written in a signal handler, which can interrupt `malloc` while it holds its lock
//! or is half way through a change. So from then on Rust's allocator gives the reporting thread
//! memory from a region of its own, in order, and that thread frees none: the process is about to
//! end. Every other thread keeps the system's allocator. Text that the runtime builds for the
//! program is freed with the system's `free`, so no address of the region may reach one.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

unsafe extern "C" {
    /// `pthread_self(3)`: which thread this is, never null. It may be called in a signal handler,
    /// and allocates nothing, as reading a thread-local variable may on macOS.
    pub(super) safe fn pthread_self() -> *mut c_void;
}

/// The address space held for the report, in bytes: some million calls and their text. Only what
/// is used takes memory.
pub(super) const SIZE: usize = 4 << 30;

/// The allocator of the runtime's own values: the system's, and the reserve for the thread that
/// reports calls that went too deep. Arrays, lists and text of the program take theirs from
/// [`memory`](crate::memory), which asks the system.
pub(super) struct Reserve;

/// The runtime's allocator.
#[global_allocator]
static ALLOCATOR: Reserve = Reserve;

/// What `pthread_self` gives in the thread that uses the reserve, 0 while none does.
static OWNER: AtomicUsize = AtomicUsize::new(0);
/// The address of the reserve's next free byte.
static NEXT: AtomicUsize = AtomicUsize::new(0);
/// The address the reserve ends at.
static LAST: AtomicUsize = AtomicUsize::new(0);

impl Reserve {
    /// Takes every allocation of this thread from the [`SIZE`] bytes at `start` from now on.
    pub(super) fn open(start: usize) {
        NEXT.store(start, Ordering::Relaxed);
        LAST.store(start + SIZE, Ordering::Relaxed);
        OWNER.store(pthread_self().addr(), Ordering::Release);
    }

    /// Whether this thread uses the reserve. Until one does, this costs one load.
    fn is_open() -> bool {
        let owner = OWNER.load(Ordering::Acquire);
        owner != 0 && owner == pthread_self().addr()
    }

    /// Room for `layout` in the reserve, or null when it is used up.
    fn take(layout: Layout) -> *mut u8 {
        // Room to move up to the alignment.
        let bytes = layout.size() + layout.align();
        let start = NEXT.fetch_add(bytes, Ordering::Relaxed);
        if start + bytes > LAST.load(Ordering::Relaxed) {
            return std::ptr::null_mut();
        }
        std::ptr::with_exposed_provenance_mut(start.next_multiple_of(layout.align()))
    }
}

// SAFETY: every method hands on to `System` but on the thread that opened the reserve. There each
// allocation is a part of the reserve no other has, and nothing is freed. That thread ends the
// process and gives nothing it allocates to another, so no address of the reserve reaches `System`.
unsafe impl GlobalAlloc for Reserve {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if Self::is_open() {
            return Self::take(layout);
        }
        // SAFETY: the caller's promise, passed on.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        if !Self::is_open() {
            // SAFETY: the caller's promise, passed on: only the reserve's own thread holds memory
            // that is not the system's.
            unsafe { System.dealloc(pointer, layout) }
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if Self::is_open() {
            // The system gives out zeroed pages, and no part of the reserve is used twice.
            return Self::take(layout);
        }
        // SAFETY: the caller's promise, passed on.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if !Self::is_open() {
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
