//! The functions `crates/driver/library/hashlib.byn` declares with `@builtin` (decision 0072):
//! SHA-256 and SHA-1 by the processor's own instructions (roadmap 1.7.138 and 1.7.146), and
//! SHA-512 with sums that may pass their range (roadmap 1.7.146). `hashlib_rounds.byn` has the
//! same rounds in Baryon for a processor without the instructions and for bytes apart.

#![allow(unsafe_code, reason = "exported to compiled code")]

use crate::{sha1, sha256, sha512};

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

/// The header of an `Array[u64, 1]` that compiled code lends.
#[repr(C)]
#[derive(Debug)]
pub struct HashConstants {
    /// The first element.
    pub data: *const u64,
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
    // SAFETY: the caller guarantees the elements.
    let found = unsafe { words(state.data, state.length, state.stride) };
    // SAFETY: as above.
    let blocks = unsafe { side_by_side(data, start, blocks) };
    let (Some(words), Some(blocks)) = (found, blocks) else {
        return 0;
    };
    let mut worked = words.map(low);
    let done = sha256::work(&mut worked, blocks);
    // SAFETY: `words` found the elements there, which are writable as the caller guarantees.
    unsafe { *state.data.cast() = worked.map(u64::from) };
    i64::from(done)
}

/// [`baryon_rt_hashlib_sha256`] for SHA-1, whose `state` has five words.
///
/// Cost: under a millisecond for each million bytes.
///
/// # Safety
///
/// As [`baryon_rt_hashlib_sha256`].
///
/// # Example
///
/// ```
/// use runtime::{HashState, HashedBytes, baryon_rt_hashlib_sha1};
///
/// let mut words = [0_u64; 5];
/// let bytes = [0_u8; 64];
/// let mut state = HashState { data: words.as_mut_ptr(), length: 5, stride: 1 };
/// let data = HashedBytes { data: bytes.as_ptr(), length: 64, stride: 1 };
/// // SAFETY: both headers describe the arrays above.
/// let done = unsafe { baryon_rt_hashlib_sha1(&mut state, &data, 0, 1) };
/// assert_eq!(done == 1, words != [0; 5]);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_hashlib_sha1(
    state: *mut HashState,
    data: *const HashedBytes,
    start: i64,
    blocks: i64,
) -> i64 {
    // SAFETY: the caller guarantees that the header is readable.
    let state = unsafe { &*state };
    // SAFETY: the caller guarantees the elements.
    let found = unsafe { words(state.data, state.length, state.stride) };
    // SAFETY: as above.
    let blocks = unsafe { side_by_side(data, start, blocks) };
    let (Some(words), Some(blocks)) = (found, blocks) else {
        return 0;
    };
    let mut worked = words.map(low);
    let done = sha1::work(&mut worked, blocks);
    // SAFETY: `words` found the elements there, which are writable as the caller guarantees.
    unsafe { *state.data.cast() = worked.map(u64::from) };
    i64::from(done)
}

/// Works `blocks` blocks of 128 bytes of `data`, from the byte `start`, into SHA-512's eight words
/// `state`, each round adding one of the 80 `constants`. Gives 1, or 0 when it changed nothing: for
/// bytes that do not lie side by side and for blocks that `data` does not have.
///
/// Cost: about two milliseconds for each million bytes.
///
/// # Safety
///
/// As [`baryon_rt_hashlib_sha256`], and `constants` points to the header of an array whose elements
/// are readable.
///
/// # Example
///
/// ```
/// use runtime::{HashConstants, HashState, HashedBytes, baryon_rt_hashlib_sha512};
///
/// let (mut words, constants, bytes) = ([0_u64; 8], [0_u64; 80], [0_u8; 128]);
/// let mut state = HashState { data: words.as_mut_ptr(), length: 8, stride: 1 };
/// let constants = HashConstants { data: constants.as_ptr(), length: 80, stride: 1 };
/// let data = HashedBytes { data: bytes.as_ptr(), length: 128, stride: 1 };
/// // SAFETY: the headers describe the arrays above.
/// let done = unsafe { baryon_rt_hashlib_sha512(&mut state, &constants, &data, 0, 1) };
/// assert_eq!(done, 1);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn baryon_rt_hashlib_sha512(
    state: *mut HashState,
    constants: *const HashConstants,
    data: *const HashedBytes,
    start: i64,
    blocks: i64,
) -> i64 {
    // SAFETY: the caller guarantees that the header is readable.
    let state = unsafe { &*state };
    // SAFETY: the caller guarantees the elements.
    let found = unsafe { words(state.data, state.length, state.stride) };
    // SAFETY: as above.
    let constants = unsafe { &*constants };
    // SAFETY: as above.
    let constants = unsafe { words(constants.data, constants.length, constants.stride) };
    // SAFETY: as above.
    let blocks = unsafe { side_by_side(data, start, blocks) };
    let (Some(mut worked), Some(constants), Some(blocks)) = (found, constants, blocks) else {
        return 0;
    };
    sha512::work(&mut worked, &constants, blocks);
    // SAFETY: `words` found the elements there, which are writable as the caller guarantees.
    unsafe { *state.data.cast() = worked };
    1
}

/// The low half of an element that holds a word of 32 bits; its high half is zero.
fn low(word: u64) -> u32 {
    u32::try_from(word).unwrap_or_default()
}

/// The `length` words from `data`, `stride` elements apart, when they are `COUNT` side by side.
///
/// # Safety
///
/// The elements are readable.
unsafe fn words<const COUNT: usize>(
    data: *const u64,
    length: i64,
    stride: i64,
) -> Option<[u64; COUNT]> {
    if usize::try_from(length) != Ok(COUNT) || stride != 1 {
        return None;
    }
    // SAFETY: there are `COUNT` elements side by side, readable as the caller guarantees.
    Some(unsafe { *data.cast() })
}

/// The `blocks` blocks of `BLOCK` bytes of `data` from the byte `start`, or `None` when `data` does
/// not have them all or its bytes do not lie side by side.
///
/// # Safety
///
/// `data` points to a header whose elements are readable while the result is used.
unsafe fn side_by_side<'a, const BLOCK: usize>(
    data: *const HashedBytes,
    start: i64,
    blocks: i64,
) -> Option<&'a [[u8; BLOCK]]> {
    // SAFETY: the caller guarantees that the header is readable.
    let data = unsafe { &*data };
    let length = usize::try_from(data.length).ok()?;
    if length == 0 || data.stride != 1 {
        return None;
    }
    // SAFETY: `data` has `length` elements side by side, readable as the caller guarantees.
    let bytes = unsafe { std::slice::from_raw_parts(data.data, length) };
    let start = usize::try_from(start).ok()?;
    let end = usize::try_from(blocks)
        .ok()?
        .checked_mul(BLOCK)?
        .checked_add(start)?;
    Some(bytes.get(start..end)?.as_chunks().0)
}
