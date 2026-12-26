//! The allocator shim: heap memory for arrays and other owned values, from the system allocator.
//!
//! The design plan asks for "an allocator shim over the system `malloc`". Rust's
//! [`System`] allocator is exactly that: `malloc` and `free`, or `posix_memalign` when the
//! alignment is larger than `malloc` guarantees. Going through it rather than calling `malloc`
//! directly keeps the shim free of hand-written foreign declarations, and leaves one place to
//! swap in a different allocator, with a benchmark to justify it.
//!
//! The system allocator maps big requests straight from the operating system, whose pages are only
//! backed by memory once written. On Linux the `large_blocks` module decides where in such a block
//! an array starts, how large its pages are and whether the block is kept once the array is freed.
//! What a program calls for each list, text and small array, [`allocate`] and [`deallocate`],
//! leaves those blocks to functions of their own, so that the rest is short enough for the compiler
//! to put into its callers (roadmap 2.37).

use crate::large_blocks;
use crate::panic::Failure;
use std::alloc::{GlobalAlloc, Layout, System};
use std::num::NonZeroUsize;
use std::ptr::NonNull;

/// The layout of an array of `count` elements of `element_size` bytes each, aligned to `align`.
///
/// # Errors
///
/// [`Failure::NegativeLength`] for a negative `count`, [`Failure::ArrayTooLarge`] when the size in
/// bytes overflows, and [`Failure::InvalidLayout`] for an alignment that is not a power of two.
pub(crate) fn array_layout(
    count: i64,
    element_size: usize,
    align: usize,
) -> Result<Layout, Failure<'static>> {
    let Ok(elements) = usize::try_from(count) else {
        return Err(Failure::NegativeLength { count });
    };
    let too_large = Failure::ArrayTooLarge {
        count,
        element_size,
    };
    let bytes = elements.checked_mul(element_size).ok_or(too_large)?;
    Layout::from_size_align(bytes, align).map_err(|_| {
        if align.is_power_of_two() {
            too_large
        } else {
            Failure::InvalidLayout { bytes, align }
        }
    })
}

/// The layout of a value of `bytes` bytes aligned to `align`.
///
/// # Errors
///
/// [`Failure::InvalidLayout`] for an alignment that is not a power of two, or a size that
/// overflows once rounded up to it.
pub(crate) fn layout(bytes: usize, align: usize) -> Result<Layout, Failure<'static>> {
    Layout::from_size_align(bytes, align).map_err(|_| Failure::InvalidLayout { bytes, align })
}

/// Allocates uninitialized memory for `layout`.
///
/// A zero-sized layout allocates nothing and returns a pointer whose address is the alignment:
/// never null, suitably aligned, and never read or written through. [`deallocate`] knows not to
/// free it. An empty array therefore costs no system call.
///
/// # Errors
///
/// [`Failure::OutOfMemory`] when the system allocator returns null.
pub(crate) fn allocate(layout: Layout) -> Result<NonNull<u8>, Failure<'static>> {
    allocate_for::<false>(layout)
}

/// [`allocate`] for an array, whose large ones may lie on disk (`large_blocks/disk.rs`). A text
/// never does, since the system allocator resizes it ([`resize`]).
///
/// # Errors
///
/// As [`allocate`], and [`Failure::Message`] when the array fits neither in memory nor on the disk
/// that it may use.
pub(crate) fn allocate_array(layout: Layout) -> Result<NonNull<u8>, Failure<'static>> {
    allocate_for::<true>(layout)
}

/// [`allocate_array`] or, unless `ARRAY`, [`allocate`]. The two differ only past the comparisons
/// that every request makes.
///
/// # Errors
///
/// As [`allocate_array`].
fn allocate_for<const ARRAY: bool>(layout: Layout) -> Result<NonNull<u8>, Failure<'static>> {
    if layout.size() == 0 {
        return Ok(dangling(layout));
    }
    let pointer = if layout.size() < large_blocks::SMALL {
        // SAFETY: `GlobalAlloc::alloc` requires a layout of non-zero size, checked above.
        #[allow(unsafe_code, reason = "calls the system allocator")]
        unsafe {
            System.alloc(layout)
        }
    } else {
        allocate_large::<ARRAY>(layout)?
    };
    match NonNull::new(pointer) {
        Some(pointer) => Ok(pointer),
        None => again(layout.size(), || allocate_for::<ARRAY>(layout)),
    }
}

/// What `request` gives once the kept blocks of freed arrays have gone back to the system, for a
/// request of `bytes` bytes that the system has just refused.
///
/// # Errors
///
/// [`Failure::OutOfMemory`] when no block was kept, so nothing has changed, and what `request`
/// fails with.
#[cold]
#[inline(never)]
fn again(
    bytes: usize,
    request: impl FnOnce() -> Result<NonNull<u8>, Failure<'static>>,
) -> Result<NonNull<u8>, Failure<'static>> {
    if large_blocks::release() {
        request()
    } else {
        Err(Failure::OutOfMemory { bytes })
    }
}

/// [`allocate_for`] for a layout of at least `large_blocks::SMALL` bytes. Null when the system
/// allocator returns null.
///
/// # Errors
///
/// [`Failure::Message`] as [`allocate_array`].
#[cold]
#[inline(never)]
fn allocate_large<const ARRAY: bool>(layout: Layout) -> Result<*mut u8, Failure<'static>> {
    large_blocks::raise();
    if layout.size() < large_blocks::MAPPED {
        // SAFETY: the caller's layout has at least `SMALL` bytes, so its size is not zero.
        #[allow(unsafe_code, reason = "calls the system allocator")]
        return Ok(unsafe { System.alloc(layout) });
    }
    if ARRAY && layout.size() >= large_blocks::LONG {
        return match large_blocks::on_disk(layout) {
            Some(on_disk) => on_disk.map(NonNull::as_ptr),
            None => Ok(in_memory(layout, false)),
        };
    }
    Ok(new_block(layout, false))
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

/// The size in bytes below which [`allocate_zeroed`] writes the zeros itself: 2.5 MiB, the size up
/// to which an array gets the memory of a freed one, whose pages are there already.
///
/// Pages the system hands out empty are filled by the threads that first write them, and with pages
/// of 4 KiB those threads wait for each other in the system: measuring the sources of a 512 by 512
/// image, whose arrays have 2 MiB, took 73 ms on four cores with `calloc` and takes 40 with the
/// zeros written here (roadmap 2.49). A larger array gains from having its pages cleared on every
/// core. For the smallest blocks `calloc` is slower too, by about 8 ns, since glibc's does
/// not use the blocks that `malloc` keeps at hand for each thread.
const WRITTEN_ZEROS: usize = large_blocks::KEPT;

/// Allocates memory for `layout` with every byte zero, for `Array.zeros` and for memory that is
/// read into, such as an array filled from a file. A zero-sized layout allocates nothing, as in
/// [`allocate`].
///
/// Cost: one pass over the memory below [`WRITTEN_ZEROS`] bytes. The system allocator maps a larger
/// request as fresh pages, which the operating system zeroes as each is first touched, so that
/// costs no pass over its large pages. `large_blocks::touch` has it clear the small ones at once.
///
/// # Errors
///
/// [`Failure::OutOfMemory`] when the system allocator returns null.
#[allow(
    clippy::inline_always,
    reason = "a call of its own made a loop of small arrays 6% slower (roadmap 2.54)"
)]
#[inline(always)]
pub(crate) fn allocate_zeroed(layout: Layout) -> Result<NonNull<u8>, Failure<'static>> {
    if layout.size() == 0 {
        return Ok(dangling(layout));
    }
    if layout.size() < WRITTEN_ZEROS {
        let pointer = allocate(layout)?;
        // SAFETY: the allocation holds `layout.size()` bytes and nothing else refers to it.
        #[allow(unsafe_code, reason = "writes the zeros of a block of few pages")]
        unsafe {
            pointer.write_bytes(0, layout.size());
        }
        return Ok(pointer);
    }
    allocate_zeroed_large(layout)
}

/// [`allocate_zeroed`] for a layout of at least [`WRITTEN_ZEROS`] bytes. It stands alone so that
/// the rest, which a program calls for each small `Array.zeros`, is part of its callers, as
/// [`allocate`] is.
///
/// # Errors
///
/// [`Failure::OutOfMemory`] when the system allocator returns null.
#[cold]
#[inline(never)]
fn allocate_zeroed_large(layout: Layout) -> Result<NonNull<u8>, Failure<'static>> {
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
        None => again(layout.size(), || allocate_zeroed_large(layout)),
    }
}

/// Frees memory [`allocate`] or [`allocate_zeroed`] returned.
///
/// # Safety
///
/// `pointer` came from [`allocate`] or [`allocate_zeroed`] with this same `layout` and has not
/// been freed since.
#[allow(unsafe_code, reason = "frees memory through the system allocator")]
pub(crate) unsafe fn deallocate(pointer: NonNull<u8>, layout: Layout) {
    if layout.size() == 0 {
        return;
    }
    if layout.size() < large_blocks::MAPPED {
        // SAFETY: `allocate` got the memory from `System` with this layout, and the caller
        // guarantees that it has not been freed.
        unsafe { System.dealloc(pointer.as_ptr(), layout) }
    } else {
        // SAFETY: the caller guarantees what `deallocate_large` asks for.
        unsafe { deallocate_large(pointer, layout) }
    }
}

/// [`deallocate`] for a layout of at least `large_blocks::MAPPED` bytes.
///
/// # Safety
///
/// As for [`deallocate`].
#[allow(unsafe_code, reason = "frees memory through the system allocator")]
#[cold]
#[inline(never)]
unsafe fn deallocate_large(pointer: NonNull<u8>, layout: Layout) {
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

/// The longest text that moves to a block of its own when it outgrows the one it has, where a longer
/// one is left to the system's `realloc`. Every thread has freed blocks of up to 1,032 bytes at
/// hand in glibc, and reaches them without a lock.
const SHORT_TEXT: usize = 1024;

/// Gives a text at `pointer` a block of at least `needed` bytes that holds its first `used` bytes:
/// the one it has when that is long enough, and otherwise one of `size` bytes, which is at least
/// `needed` and not zero.
///
/// The block of a text is the system's own at any size, since `large_blocks` moves the start of no
/// array of bytes.
///
/// A text's block may be longer than the text: `text += piece` leaves room at its end. The
/// system's `realloc` and `free` need no size, which is why neither this function nor
/// [`deallocate`] has to be told the block's.
///
/// Cost: `realloc` takes the lock of the part of memory the block lies in, even when the block
/// stays, and in a `prange` loop the threads waited for each other there: five letters added to a
/// text of a few hundred took 43 ns on four cores and 17 on one. So it is called only for a text of
/// more than [`SHORT_TEXT`] bytes that is out of room (roadmap 2.50).
///
/// # Errors
///
/// [`Failure::OutOfMemory`] when the system allocator returns null.
///
/// # Safety
///
/// `pointer` came from [`allocate`] or this function with an alignment of 1, holds `used` bytes, at
/// least one, and has not been freed. It must not be used again when the call succeeds.
#[allow(unsafe_code, reason = "calls the system allocator")]
pub(crate) unsafe fn resize(
    pointer: *mut u8,
    used: usize,
    needed: usize,
    size: usize,
) -> Result<NonNull<u8>, Failure<'static>> {
    // SAFETY: the caller guarantees that the block is the system allocator's.
    if unsafe { room(pointer) } >= needed {
        return NonNull::new(pointer).ok_or(Failure::OutOfMemory { bytes: size });
    }
    let old = layout(used, 1)?;
    // A size `Layout` refuses is one the system would refuse too.
    let new = layout(size, 1)?;
    if size <= SHORT_TEXT {
        let moved = allocate(new)?;
        // SAFETY: the old block holds `used` bytes, and the new one has room for more.
        unsafe { std::ptr::copy_nonoverlapping(pointer, moved.as_ptr(), used) };
        // SAFETY: the caller guarantees that the block has not been freed and is not used again.
        unsafe { System.dealloc(pointer, old) };
        return Ok(moved);
    }
    // SAFETY: the caller guarantees the pointer, and `size` is neither zero nor too large.
    let grown = unsafe { System.realloc(pointer, old, size) };
    match NonNull::new(grown) {
        Some(grown) => Ok(grown),
        // SAFETY: a refused `realloc` leaves the block as it was, so the caller's guarantee holds.
        None => again(size, || unsafe { resize(pointer, used, needed, size) }),
    }
}

/// The bytes the system's block at `pointer` has room for, at least as many as were asked for. The
/// allocator keeps the number beside the block, so this reads one word and takes no lock.
///
/// # Safety
///
/// `pointer` came from the system allocator and has not been freed.
#[allow(unsafe_code, reason = "asks the system allocator for a block's size")]
unsafe fn room(pointer: *const u8) -> usize {
    // Rust's own allocator interface does not offer this question.
    #[allow(unsafe_code, reason = "declares a function of the C library")]
    unsafe extern "C" {
        /// `malloc_usable_size(3)`, which macOS calls `malloc_size(3)`.
        #[cfg_attr(target_os = "macos", link_name = "malloc_size")]
        fn malloc_usable_size(block: *const u8) -> usize;
    }
    // SAFETY: the caller guarantees the pointer, which the function only reads beside.
    unsafe { malloc_usable_size(pointer) }
}

/// The non-null, aligned pointer a zero-sized allocation stands for.
fn dangling(layout: Layout) -> NonNull<u8> {
    // `Layout` guarantees a non-zero power-of-two alignment, so the fallback is never taken.
    let align = NonZeroUsize::new(layout.align()).unwrap_or(NonZeroUsize::MIN);
    NonNull::without_provenance(align)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_aligned_writable_memory() {
        let layout = array_layout(1000, 8, 64).unwrap();
        let pointer = allocate(layout).unwrap();
        assert_eq!(pointer.as_ptr().addr() % 64, 0);
        // SAFETY: the allocation holds 1000 `f64`s, aligned to 64 bytes, and nothing else refers
        // to it while the slice lives. Floats have no invalid bit patterns.
        #[allow(unsafe_code, reason = "views the allocation under test as a slice")]
        let values =
            unsafe { std::slice::from_raw_parts_mut(pointer.cast::<f64>().as_ptr(), 1000) };
        values.fill(1.5);
        assert!(
            values
                .iter()
                .all(|&value| (value - 1.5).abs() < f64::EPSILON)
        );
        // SAFETY: `pointer` came from `allocate` with `layout` and is freed once.
        #[allow(unsafe_code, reason = "frees the allocation under test")]
        unsafe {
            deallocate(pointer, layout);
        }
    }

    #[test]
    fn zeroed_memory_is_all_zero() {
        let layout = array_layout(1000, 8, 8).unwrap();
        let pointer = allocate_zeroed(layout).unwrap();
        // SAFETY: the allocation holds 8000 initialized bytes, and nothing else refers to it.
        #[allow(unsafe_code, reason = "views the allocation under test as a slice")]
        let bytes = unsafe { std::slice::from_raw_parts(pointer.as_ptr(), 8000) };
        assert!(bytes.iter().all(|&byte| byte == 0));
        // SAFETY: `pointer` came from `allocate_zeroed` with `layout` and is freed once.
        #[allow(unsafe_code, reason = "frees the allocation under test")]
        unsafe {
            deallocate(pointer, layout);
        }
        let empty = array_layout(0, 8, 32).unwrap();
        assert_eq!(allocate_zeroed(empty).unwrap().as_ptr().addr(), 32);
    }

    /// Memory a freed array has written holds zeros again, on both sides of the size from which
    /// the system provides them.
    #[test]
    fn reused_memory_is_all_zero() {
        for size in [
            WRITTEN_ZEROS / 2,
            WRITTEN_ZEROS - 8,
            WRITTEN_ZEROS,
            2 * WRITTEN_ZEROS,
        ] {
            let layout = array_layout(1, size, 8).unwrap();
            for _ in 0..2 {
                let pointer = allocate_zeroed(layout).unwrap();
                // SAFETY: the allocation holds `size` initialized bytes, and nothing else refers
                // to it.
                #[allow(unsafe_code, reason = "views the allocation under test as a slice")]
                let bytes = unsafe { std::slice::from_raw_parts_mut(pointer.as_ptr(), size) };
                assert!(bytes.iter().all(|&byte| byte == 0));
                bytes.fill(255);
                // SAFETY: `pointer` came from `allocate_zeroed` with `layout` and is freed once.
                #[allow(unsafe_code, reason = "frees the allocation under test")]
                unsafe {
                    deallocate(pointer, layout);
                }
            }
        }
    }

    /// A text's block is kept while it has room, and otherwise its bytes move to a longer one,
    /// short or long.
    #[test]
    #[allow(
        unsafe_code,
        reason = "calls the function under test and frees its block"
    )]
    fn a_resized_block_keeps_its_bytes() {
        let first = allocate(layout(3, 1).unwrap()).unwrap();
        // SAFETY: the block holds three bytes.
        unsafe { std::ptr::copy_nonoverlapping(b"abc".as_ptr(), first.as_ptr(), 3) };
        // SAFETY: the block came from `allocate` and holds three bytes.
        let same = unsafe { resize(first.as_ptr(), 3, 3, 64) }.unwrap();
        assert_eq!(same, first);
        let mut block = same;
        for size in [100, SHORT_TEXT, SHORT_TEXT + 1, 100_000, 8 << 20] {
            // SAFETY: the block came from the call before and holds three bytes.
            block = unsafe { resize(block.as_ptr(), 3, size, size) }.unwrap();
            // SAFETY: the block has room for more than three bytes, of which three are written.
            let kept = unsafe { std::slice::from_raw_parts(block.as_ptr(), 3) };
            assert_eq!(kept, b"abc");
            // SAFETY: the block came from the system allocator and has not been freed.
            assert!(unsafe { room(block.as_ptr()) } >= size);
            // SAFETY: the last of the `size` bytes the block has room for.
            let last = unsafe { block.add(size - 1) };
            // SAFETY: as above.
            unsafe { last.write(1) };
        }
        // SAFETY: the block is freed once. The system needs no size for a text's.
        unsafe { deallocate(block, layout(3, 1).unwrap()) };
    }

    #[test]
    fn an_empty_array_is_an_aligned_pointer_and_no_allocation() {
        let layout = array_layout(0, 8, 32).unwrap();
        let pointer = allocate(layout).unwrap();
        assert_eq!(pointer.as_ptr().addr(), 32);
        // SAFETY: a zero-sized allocation from `allocate`; freeing it does nothing.
        #[allow(unsafe_code, reason = "frees the empty allocation under test")]
        unsafe {
            deallocate(pointer, layout);
        }
    }

    #[test]
    fn rejects_negative_overflowing_and_misaligned_arrays() {
        assert_eq!(
            array_layout(-1, 8, 8),
            Err(Failure::NegativeLength { count: -1 })
        );
        assert_eq!(
            array_layout(i64::MAX, 8, 8),
            Err(Failure::ArrayTooLarge {
                count: i64::MAX,
                element_size: 8
            })
        );
        assert_eq!(
            array_layout(4, 8, 3),
            Err(Failure::InvalidLayout {
                bytes: 32,
                align: 3
            })
        );
        assert_eq!(
            layout(8, 0),
            Err(Failure::InvalidLayout { bytes: 8, align: 0 })
        );
    }

    #[test]
    fn reports_memory_the_system_cannot_provide() {
        let layout = layout(isize::MAX.cast_unsigned() - 64, 8).unwrap();
        assert_eq!(
            allocate(layout),
            Err(Failure::OutOfMemory {
                bytes: layout.size()
            })
        );
    }
}
