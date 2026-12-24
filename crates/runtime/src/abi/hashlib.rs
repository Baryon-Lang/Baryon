//! The function `crates/driver/library/hashlib.byn` declares with `@builtin` (decision 0072):
//! SHA-256 by the processor's own instructions (roadmap 1.7.138). `hashlib_rounds.byn` has the
//! same rounds in Baryon for a processor without them.

#![allow(unsafe_code, reason = "exported to compiled code")]

use crate::sha256::{BLOCK, available, work};

/// The header of an `Array[u64, 1]` that compiled code lends for writing.
#[repr(C)]
#[derive(Debug)]
pub struct HashState {
    /// The first element.
    pub data: *mut u64,
    /// How many there are.
    pub length: i64,
    /// How many elements apart they are.
    pub stride: i64,
}

/// The header of an `Array[u8, 1]` that compiled code lends.
#[repr(C)]
#[derive(Debug)]
pub struct HashedBytes {
    /// The first element.
    pub data: *const u8,
    /// How many there are.
    pub length: i64,
    /// How many elements apart they are.
    pub stride: i64,
}

/// Works `blocks` blocks of 64 bytes of `data`, from the byte `start`, into SHA-256's eight words
/// `state`, each in the low 32 bits of an element. Gives 1, or 0 when it changed nothing: on a
/// processor without instructions for SHA-256, for bytes that do not lie side by side, and for
/// blocks that `data` does not have. The caller then does the rounds itself.
///
/// Cost: under a millisecond for each million bytes.
///
/// # Safety
///
/// `state` and `data` point to the headers of arrays whose elements are readable, and those of
/// `state` writable, for the length of the call.
///
/// # Example
///
/// ```
/// use runtime::{HashState, HashedBytes, baryon_rt_hashlib_sha256};
///
/// let mut words = [0_u64; 8];
/// let bytes = [0_u8; 64];
/// let mut state = HashState { data: words.as_mut_ptr(), length: 8, stride: 1 };
/// let data = HashedBytes { data: bytes.as_ptr(), length: 64, stride: 1 };
/// // SAFETY: both headers describe the arrays above.
/// let done = unsafe { baryon_rt_hashlib_sha256(&mut state, &data, 0, 1) };
/// assert_eq!(done == 1, words != [0; 8]);
/// // There is no second block.
/// // SAFETY: as before.
/// assert_eq!(unsafe { baryon_rt_hashlib_sha256(&mut state, &data, 0, 2) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_hashlib_sha256(
    state: *mut HashState,
    data: *const HashedBytes,
    start: i64,
    blocks: i64,
) -> i64 {
    // SAFETY: the caller guarantees that the header is readable.
    let state = unsafe { &*state };
    // SAFETY: as above.
    let data = unsafe { &*data };
    let length = usize::try_from(data.length).unwrap_or(0);
    if length == 0 || data.stride != 1 || state.length != 8 || state.stride != 1 || !available() {
        return 0;
    }
    // SAFETY: `data` has `length` elements side by side, readable as the caller guarantees.
    let bytes = unsafe { std::slice::from_raw_parts(data.data, length) };
    let asked = usize::try_from(start)
        .ok()
        .zip(usize::try_from(blocks).ok());
    let Some(bytes) = asked.and_then(|(start, blocks)| {
        let end = blocks.checked_mul(BLOCK)?.checked_add(start)?;
        bytes.get(start..end)
    }) else {
        return 0;
    };
    // SAFETY: `state` holds eight elements side by side, which only this call reads or writes.
    let held = unsafe { &mut *state.data.cast::<[u64; 8]>() };
    // The high half of each element is zero.
    let mut words = held.map(|word| u32::try_from(word).unwrap_or_default());
    work(&mut words, bytes.as_chunks().0);
    *held = words.map(u64::from);
    1
}
