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
        allocate_large(layout)
    };
    match NonNull::new(pointer) {
        Some(pointer) => Ok(pointer),
        None => again(layout.size(), || allocate(layout)),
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

/// [`allocate`] for a layout of at least `large_blocks::SMALL` bytes. Null when the system
/// allocator returns null.
#[cold]
#[inline(never)]
fn allocate_large(layout: Layout) -> *mut u8 {
    large_blocks::raise();
    if layout.size() < large_blocks::MAPPED {
        // SAFETY: the caller's layout has at least `SMALL` bytes, so its size is not zero.
        #[allow(unsafe_code, reason = "calls the system allocator")]
        return unsafe { System.alloc(layout) };
    }
    match large_blocks::whole(layout) {
        Some(whole) => large_blocks::allocate(whole, layout, false),
        // SAFETY: the caller's layout has at least `SMALL` bytes, so its size is not zero.
        #[allow(unsafe_code, reason = "calls the system allocator")]
        None => large_blocks::plain(unsafe { System.alloc(large_blocks::apart(layout)) }, layout),
    }
}

/// The size in bytes below which [`allocate_zeroed`] writes the zeros itself: 2.5 MiB, the size up
/// to which an array gets the memory of a freed one, whose pages are there already.
///
/// Pages the system hands out empty are filled by the threads that first write them, and with pages
/// of 4 KiB those threads wait for each other in the system: measuring the sources of a 512 by 512
/// image, whose arrays have 2 MiB, took 73 ms on four cores with `calloc` and takes 40 with the
/// zeros written here (roadmap 2.49). A larger array gains from a `prange` loop that fills it on
/// every core. For the smallest blocks `calloc` is slower too, by about 8 ns, since glibc's does
/// not use the blocks that `malloc` keeps at hand for each thread.
const WRITTEN_ZEROS: usize = large_blocks::KEPT;

/// Allocates memory for `layout` with every byte zero, for `Array.zeros` and for memory that is
/// read into, such as an array filled from a file. A zero-sized layout allocates nothing, as in
/// [`allocate`].
///
/// Cost: one pass over the memory below [`WRITTEN_ZEROS`] bytes. The system allocator maps a larger
/// request as fresh pages, which the operating system zeroes as each is first touched, so that
/// costs no pass.
///
/// # Errors
///
/// [`Failure::OutOfMemory`] when the system allocator returns null.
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
    let pointer = match large_blocks::whole(layout) {
        Some(whole) => large_blocks::allocate(whole, layout, true),
        // SAFETY: `GlobalAlloc::alloc_zeroed` requires a layout of non-zero size, checked above.
        #[allow(unsafe_code, reason = "calls the system allocator")]
        None => large_blocks::plain(
            unsafe { System.alloc_zeroed(large_blocks::apart(layout)) },
            layout,
        ),
    };
    match NonNull::new(pointer) {
        Some(pointer) => Ok(pointer),
        None => again(layout.size(), || allocate_zeroed(layout)),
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

/// Makes the block of a text at `pointer`, whose first `used` bytes are kept, `size` bytes long,
/// where it is when the system can and elsewhere otherwise. `size` is not zero.
///
/// The block of a text is the system's own at any size, since `large_blocks` moves the start of no
/// array of bytes.
///
/// A text's block may be longer than the text: `text += piece` leaves room at its end. The
/// system's `realloc` and `free` need no size, which is why neither this function nor
/// [`deallocate`] has to be told the block's.
///
/// # Errors
///
/// [`Failure::OutOfMemory`] when the system allocator returns null.
///
/// # Safety
///
/// `pointer` came from [`allocate`] or this function with an alignment of 1, holds `used` bytes, and has
/// not been freed. It must not be used again when the call succeeds.
#[allow(unsafe_code, reason = "calls the system allocator")]
pub(crate) unsafe fn resize(
    pointer: *mut u8,
    used: usize,
    size: usize,
) -> Result<NonNull<u8>, Failure<'static>> {
    let layout = layout(used, 1)?;
    // A size `Layout` refuses is one the system would refuse too.
    self::layout(size, 1)?;
    // SAFETY: the caller guarantees the pointer, and `size` is neither zero nor too large.
    let grown = unsafe { System.realloc(pointer, layout, size) };
    match NonNull::new(grown) {
        Some(grown) => Ok(grown),
        // SAFETY: a refused `realloc` leaves the block as it was, so the caller's guarantee holds.
        None => again(size, || unsafe { resize(pointer, used, size) }),
    }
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
