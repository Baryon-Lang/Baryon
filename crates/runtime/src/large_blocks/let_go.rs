//! Giving the memory of a large array back to Linux while the array is still there, for a pass that
//! reads one array for the last time while it fills another: the two are then never in memory
//! whole at once (roadmap 4.2.5.26).

use super::linux::PAGE;

/// Gives the memory of `bytes`, which nothing reads again, back to the system: every small page
/// that lies wholly inside them. What they hold afterwards is not said: zeros, or what they held.
/// They stay allocated, and are freed with their array as ever.
///
/// Cost: one call of the system, and the next write to each page takes a new one, so this is for
/// megabytes at a time.
pub(crate) fn let_go(bytes: &mut [u8]) {
    #[allow(unsafe_code, reason = "declares a function of the C library")]
    unsafe extern "C" {
        /// `madvise(2)`.
        fn madvise(address: *mut u8, length: usize, advice: i32) -> i32;
    }
    /// `MADV_DONTNEED`, the same on every architecture Baryon builds for.
    const NOT_NEEDED: i32 = 4;
    let start = bytes.as_ptr().addr();
    let first = start.next_multiple_of(PAGE) - start;
    let last = ((start + bytes.len()) & !(PAGE - 1)).saturating_sub(start);
    let Some(pages) = bytes.get_mut(first..last) else {
        return;
    };
    if pages.is_empty() {
        return;
    }
    // SAFETY: the range is whole pages inside `bytes`, which this borrow alone may use. The advice
    // leaves them mapped and makes them zeros, or for an array on disk leaves them as they are:
    // valid bytes both. On any failure, such as larger pages than `PAGE`, nothing changes.
    #[allow(unsafe_code, reason = "calls the C library's madvise")]
    unsafe {
        madvise(pages.as_mut_ptr(), pages.len(), NOT_NEEDED);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pages inside are zeros afterwards, and the bytes beside them in the pages at both ends
    /// are left, whether they belong to the array or not.
    #[test]
    fn only_whole_pages_inside_are_given_back() {
        let mut bytes = vec![7_u8; 5 * PAGE];
        let start = bytes.as_ptr().addr();
        let page = start.next_multiple_of(PAGE) - start;
        let_go(&mut bytes[page + 1..page + 3 * PAGE + 9]);
        let zeros = page + PAGE..page + 3 * PAGE;
        for (index, &byte) in bytes.iter().enumerate() {
            assert_eq!(byte, if zeros.contains(&index) { 0 } else { 7 }, "{index}");
        }
        let_go(&mut bytes[page + 1..page + 9]);
        let_go(&mut []);
        assert_eq!(bytes[page + 1], 7);
    }
}
