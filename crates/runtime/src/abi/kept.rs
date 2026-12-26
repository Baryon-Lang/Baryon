//! The functions compiled code calls for the slot that keeps the value of a `@cached_property`
//! (decision 0125): one asks whether it is filled, the other fills or empties it.
//!
//! A slot is a list header in memory of its own: empty until the property is first read, then a
//! list of the one value. A read only borrows the struct, so several threads of a `prange` loop
//! may find it empty at the same time. Each computes the value and offers it here; the first one
//! is kept and the others go back to their threads, which drop them. No thread waits while
//! another computes, so a property that runs a `prange` of its own cannot deadlock.
//!
//! A release build reads the length itself, with an acquire load, and calls the runtime only for a
//! slot that must change. A debug build asks [`baryon_rt_kept_length`], which is how the nightly
//! race check follows a value from the thread that kept it to the threads that read it.

// A race-check build uses POSIX thread locks, which Helgrind follows (`parallel/pthread.rs`).
#[cfg(feature = "race-check")]
use crate::parallel::pthread::Mutex;
use std::ffi::c_void;
#[cfg(not(feature = "race-check"))]
use std::sync::Mutex;
use std::sync::PoisonError;
use std::sync::atomic::{AtomicI64, Ordering};

/// Held while a slot changes. One lock serves every slot, since each holds it for a few moves
/// only.
static SLOTS: Mutex<()> = Mutex::new(());

/// A list header as compiled code lays it out.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptList {
    /// The buffer that holds the elements.
    pub data: *mut c_void,
    /// How many elements the list has: 0 in an empty slot and 1 in a filled one.
    pub length: i64,
    /// How many elements the buffer has room for.
    pub capacity: i64,
}

/// How many values the slot at `slot` keeps: 0 or 1. What the thread that filled the slot wrote
/// before is seen after this call.
///
/// Cost: one load; a race-check build also takes the slots' lock, because Helgrind follows a lock
/// from one thread to the next and not an atomic load.
///
/// # Safety
///
/// `slot` points to a list header that other threads change only through
/// [`baryon_rt_kept_exchange`].
///
/// # Example
///
/// ```
/// use runtime::{KeptList, baryon_rt_kept_length};
///
/// let mut number = 7.5_f64;
/// let one = KeptList { data: (&raw mut number).cast(), length: 1, capacity: 1 };
/// // SAFETY: the header is this function's own.
/// assert_eq!(unsafe { baryon_rt_kept_length(&raw const one) }, 1);
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_kept_length(slot: *const KeptList) -> i64 {
    #[cfg(feature = "race-check")]
    let _held = SLOTS.lock().unwrap_or_else(PoisonError::into_inner);
    // SAFETY: the length is the header's second word, which others only change atomically.
    let length = unsafe { AtomicI64::from_ptr(slot.cast::<i64>().wrapping_add(1).cast_mut()) };
    length.load(Ordering::Acquire)
}

/// Exchanges the lists at `slot` and `value` when the slot is in the state `filled` names: to
/// fill an empty slot, `filled` is `false` and `value` holds the list of one value; to empty a
/// filled one, `filled` is `true` and `value` holds an empty list. Otherwise nothing changes. The
/// caller drops whatever `value` holds afterwards.
///
/// Cost: a short lock, taken once per value kept or dropped; never while a value is computed.
///
/// # Safety
///
/// `slot` and `value` point to list headers of one element type. Nothing else reads or writes
/// `value` during the call, and other threads reach `slot` only through this function or an
/// atomic read of its length.
///
/// # Example
///
/// ```
/// use runtime::{KeptList, baryon_rt_kept_exchange};
///
/// let empty = KeptList { data: std::ptr::null_mut(), length: 0, capacity: 0 };
/// let mut number = 7.5_f64;
/// let one = KeptList { data: (&raw mut number).cast(), length: 1, capacity: 1 };
/// let (mut slot, mut first, mut second) = (empty, one, one);
/// // SAFETY: the headers are this function's own.
/// unsafe {
///     baryon_rt_kept_exchange(&raw mut slot, &raw mut first, false);
///     baryon_rt_kept_exchange(&raw mut slot, &raw mut second, false);
/// }
/// // The first value is kept, and the second goes back.
/// assert_eq!((slot, first, second), (one, empty, one));
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_kept_exchange(
    slot: *mut KeptList,
    value: *mut KeptList,
    filled: bool,
) {
    let _held = SLOTS.lock().unwrap_or_else(PoisonError::into_inner);
    let words = slot.cast::<i64>();
    // SAFETY: the length is the header's second word, which others only read, atomically.
    let length = unsafe { AtomicI64::from_ptr(words.wrapping_add(1)) };
    if (length.load(Ordering::Relaxed) != 0) != filled {
        return;
    }
    // SAFETY: the caller guarantees the header, and every write to it holds the lock.
    let kept = unsafe { slot.read() };
    // SAFETY: the caller guarantees the header, which nothing else reaches.
    let offered = unsafe { value.read() };
    // SAFETY: the first word is the buffer's address; no thread reads it before it sees a length
    // that is not 0, which the store below gives.
    unsafe { slot.cast::<*mut c_void>().write(offered.data) };
    // SAFETY: the third word is the capacity, which is read only when the value is dropped.
    unsafe { words.wrapping_add(2).write(offered.capacity) };
    length.store(offered.length, Ordering::Release);
    // SAFETY: as for the read of `value`.
    unsafe { value.write(kept) };
}
