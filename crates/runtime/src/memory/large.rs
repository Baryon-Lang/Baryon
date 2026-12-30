//! The memory of arrays and texts of 16 KiB or more: a block that `large_blocks` lays out, or, for
//! an array of 64 MiB or more when that is allowed, a file. A program reaches these functions by
//! one comparison in those of the module above, which are part of their callers.

use super::again;
use crate::large_blocks;
use crate::panic::Failure;
use std::alloc::{GlobalAlloc, Layout, System};
use std::ptr::NonNull;

/// [`allocate`](super::allocate) for a layout of at least `large_blocks::SMALL` bytes.
///
/// # Errors
///
/// [`Failure::OutOfMemory`] when the system allocator returns null.
#[cold]
#[inline(never)]
pub(super) fn allocate(layout: Layout) -> Result<NonNull<u8>, Failure<'static>> {
    large_blocks::raise();
    let pointer = if layout.size() < large_blocks::MAPPED {
        // SAFETY: the caller's layout has at least `SMALL` bytes, so its size is not zero.
        #[allow(unsafe_code, reason = "calls the system allocator")]
        unsafe {
            System.alloc(layout)
        }
    } else {
        new_block(layout, false)
    };
    match NonNull::new(pointer) {
        Some(pointer) => Ok(pointer),
        None => again(layout.size(), || allocate(layout)),
    }
}

/// [`allocate_array`](super::allocate_array) for a layout of at least `large_blocks::SMALL` bytes.
///
/// # Errors
///
/// [`Failure::OutOfMemory`] when the system allocator returns null, and [`Failure::Message`] when
/// the array fits neither in memory nor on the disk that it may use.
#[cold]
#[inline(never)]
pub(super) fn allocate_array(layout: Layout) -> Result<NonNull<u8>, Failure<'static>> {
    if layout.size() < large_blocks::LONG {
        return allocate(layout);
    }
    if let Some(on_disk) = large_blocks::on_disk(layout) {
        return on_disk;
    }
    large_blocks::raise();
    match NonNull::new(in_memory(layout, false)) {
        Some(pointer) => Ok(pointer),
        None => again(layout.size(), || allocate_array(layout)),
    }
}

/// [`new_block`] for an array of at least `large_blocks::LONG` bytes that [`large_blocks::on_disk`]
/// left to the memory, and which it then counts.
fn in_memory(layout: Layout, zeroed: bool) -> *mut u8 {
    let pointer = new_block(layout, zeroed);
    large_blocks::in_memory(pointer, layout);
    pointer
}

/// Memory for `layout`, at least `large_blocks::MAPPED` bytes, all zeros when `zeroed`. Null when
/// the system has none.
fn new_block(layout: Layout, zeroed: bool) -> *mut u8 {
    if let Some(whole) = large_blocks::whole(layout) {
        return large_blocks::allocate(whole, layout, zeroed);
    }
    let apart = large_blocks::apart(layout);
    let block = if zeroed {
        // SAFETY: the caller's layout is not empty, and `apart` makes none smaller.
        #[allow(unsafe_code, reason = "calls the system allocator")]
        unsafe {
            System.alloc_zeroed(apart)
        }
    } else {
        // SAFETY: as above.
        #[allow(unsafe_code, reason = "calls the system allocator")]
        unsafe {
            System.alloc(apart)
        }
    };
    large_blocks::plain(block, layout)
}

/// [`allocate_zeroed`](super::allocate_zeroed) for a layout of at least `WRITTEN_ZEROS` bytes. It
/// stands alone so that the rest, which a program calls for each small `Array.zeros`, is part of
/// its callers, as [`allocate`](super::allocate) is.
///
/// # Errors
///
/// [`Failure::OutOfMemory`] when the system allocator returns null.
#[cold]
#[inline(never)]
pub(super) fn allocate_zeroed(layout: Layout) -> Result<NonNull<u8>, Failure<'static>> {
    let pointer = if layout.size() < large_blocks::LONG {
        new_block(layout, true)
    } else if let Some(on_disk) = large_blocks::on_disk(layout) {
        // The file is full of zeros, and writing to each page would send all of it to the disk.
        return on_disk;
    } else {
        in_memory(layout, true)
    };
    match NonNull::new(pointer) {
        Some(pointer) => {
            // SAFETY: the allocation holds `layout.size()` zeros and nothing else refers to it.
            #[allow(unsafe_code, reason = "writes into the new block")]
            unsafe {
                large_blocks::touch(pointer, layout.size());
            }
            Ok(pointer)
        }
        None => again(layout.size(), || allocate_zeroed(layout)),
    }
}

/// [`deallocate`](super::deallocate) for a layout of at least `large_blocks::MAPPED` bytes.
///
/// # Safety
///
/// As for [`deallocate`](super::deallocate).
#[allow(unsafe_code, reason = "frees memory through the system allocator")]
#[cold]
#[inline(never)]
pub(super) unsafe fn deallocate(pointer: NonNull<u8>, layout: Layout) {
    // SAFETY: the caller gives the array or the text up.
    if layout.size() >= large_blocks::LONG && unsafe { large_blocks::free_on_disk(pointer) } {
        return;
    }
    if let Some(whole) = large_blocks::whole(layout) {
        // SAFETY: the caller guarantees `pointer` came from `allocate` with this layout, for which
        // `whole` gives the same answer again.
        unsafe { large_blocks::deallocate(pointer, whole, layout) }
        return;
    }
    // SAFETY: `allocate` got `pointer` from `System` with the layout `apart` gives for this one,
    // and the caller guarantees that it has not been freed.
    unsafe { System.dealloc(pointer.as_ptr(), large_blocks::apart(layout)) }
    large_blocks::freed(layout.size());
}
