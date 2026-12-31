//! The blocks of other systems than Linux, which are all the system allocator's own: stand-ins for
//! what `large_blocks` does on Linux.

use crate::panic::Failure;
use std::alloc::Layout;
use std::ptr::NonNull;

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

/// Nothing: the memory goes back when its array is freed, and macOS compresses what it lacks room
/// for.
pub(crate) fn let_go(_: &mut [u8]) {}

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
