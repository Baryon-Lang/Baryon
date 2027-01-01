//! The kernels of a matrix times a vector: a few rows of the matrix summed together in registers,
//! or eight of its rows added to a line of sums.
//!
//! Each entry of the result adds its products one at a time from the first, as the [parent
//! module](super) promises, so the sums of one row cannot share a register. Those of different
//! rows can, once a block of a few columns is turned on its side: then a register holds one column
//! of the block. Where the columns are contiguous nothing needs turning.
//!
//! The widest registers are AVX-512's for `f64` and AVX's for `f32`, where twice the width would
//! go into turning. Every other processor gets loops that LLVM compiles for its own registers.

#[cfg(target_arch = "x86_64")]
pub(super) mod wide;

use super::Element;
use std::array::from_fn;

/// The rows that [`few`] sums at most, and that AVX's [`Lines::down`] adds together.
pub(super) const TOGETHER: usize = 8;

/// The kernels of one kind of register for elements of type `T`.
#[derive(Clone, Copy)]
pub(crate) struct Lines<T> {
    /// The rows that `single` sums together.
    pub(super) rows: usize,
    /// Sums `rows` rows: each of `sums` becomes the sum of the products of its row with `right`.
    /// The second function reads each row backwards, from the element it is given.
    pub(super) single: [Function<T>; 2],
    /// Sums twice as many, which keeps the adders busy while each sum waits for its last one.
    pub(super) double: [Function<T>; 2],
    /// Adds each row times its element of `right` to `sums`, which is as long as the rows.
    pub(super) down: Function<T>,
}

/// A kernel's function: the first element of its first row, the elements from one row to the next,
/// the vector, and the sums.
///
/// # Safety
///
/// The matrix holds every row the function reads, each of them contiguous: one for each of `sums`,
/// as long as `right`, or for [`Lines::down`] one for each of `right`, as long as `sums`. Nothing
/// writes them meanwhile, and the processor has the function's registers.
type Function<T> = unsafe fn(*const T, isize, &[T], &mut [T]);

/// The kernels that need no more than every processor of its kind has: eight rows at once.
pub(super) fn plain<T: Element>() -> Lines<T> {
    Lines {
        rows: TOGETHER,
        single: [eight::<T, false>, eight::<T, true>],
        double: [sixteen::<T, false>, sixteen::<T, true>],
        down: down::<T>,
    }
}

/// The sums of at most [`TOGETHER`] rows of any matrix, whose elements are `step` apart in a row:
/// for one that has fewer rows than a register holds, or skips elements along them.
///
/// # Safety
///
/// As for [`Function`], but that a row need not be contiguous.
#[allow(unsafe_code, reason = "reads a matrix compiled code points to")]
pub(super) unsafe fn few<T: Element>(
    left: *const T,
    [apart, step]: [isize; 2],
    right: &[T],
    sums: &mut [T],
) {
    let sum = match sums.len() {
        0 => return,
        1 => together::<T, 1>,
        2 => together::<T, 2>,
        3 => together::<T, 3>,
        4 => together::<T, 4>,
        5 => together::<T, 5>,
        6 => together::<T, 6>,
        7 => together::<T, 7>,
        _ => by_pairs::<T>,
    };
    // SAFETY: the caller's promise.
    unsafe { sum(left, [apart, step], right, sums) };
}

/// The sums of `ROWS` rows.
///
/// # Safety
///
/// As for [`few`].
#[allow(unsafe_code, reason = "reads a matrix compiled code points to")]
unsafe fn together<T: Element, const ROWS: usize>(
    left: *const T,
    [apart, step]: [isize; 2],
    right: &[T],
    sums: &mut [T],
) {
    let mut totals = [T::default(); ROWS];
    for (column, &value) in right.iter().enumerate() {
        let first = left.wrapping_offset(column.cast_signed() * step);
        for (row, total) in totals.iter_mut().enumerate() {
            // SAFETY: the caller promised this element.
            let element = unsafe { first.wrapping_offset(row.cast_signed() * apart).read() };
            *total = *total + element * value;
        }
    }
    sums.copy_from_slice(&totals);
}

/// `ROWS` rows of `length` elements, the first at `left` and each `apart` elements after the last.
///
/// # Safety
///
/// The matrix holds those rows, and nothing writes them while they are borrowed.
#[allow(unsafe_code, reason = "reads a matrix compiled code points to")]
#[inline]
unsafe fn rows<'matrix, T, const ROWS: usize>(
    left: *const T,
    apart: isize,
    length: usize,
) -> [&'matrix [T]; ROWS] {
    from_fn(|row| {
        let first = left.wrapping_offset(row.cast_signed() * apart);
        // SAFETY: the caller promised this row.
        unsafe { std::slice::from_raw_parts(first, length) }
    })
}

/// The sums of eight rows whose elements are contiguous, read forwards or `BACK`wards.
///
/// # Safety
///
/// As for [`Function`].
#[allow(unsafe_code, reason = "reads a matrix compiled code points to")]
unsafe fn eight<T: Element, const BACK: bool>(
    left: *const T,
    apart: isize,
    right: &[T],
    sums: &mut [T],
) {
    // SAFETY: the caller's promise.
    unsafe { by_pairs(left, [apart, if BACK { -1 } else { 1 }], right, sums) };
}

/// The sums of eight rows, two columns a step: LLVM then works on the sums of two rows in one
/// register.
///
/// # Safety
///
/// As for [`few`].
#[allow(
    unsafe_code,
    clippy::inline_always,
    reason = "reads a matrix compiled code points to; compiled by itself where the step is known"
)]
#[inline(always)]
unsafe fn by_pairs<T: Element>(
    left: *const T,
    [apart, step]: [isize; 2],
    right: &[T],
    sums: &mut [T],
) {
    let (pairs, last) = right.as_chunks::<2>();
    let mut totals = [T::default(); TOGETHER];
    for (place, [value, after]) in pairs.iter().enumerate() {
        let column = left.wrapping_offset((2 * place).cast_signed() * step);
        for (row, total) in totals.iter_mut().enumerate() {
            let at = column.wrapping_offset(row.cast_signed() * apart);
            // SAFETY: the caller promised this element of the row.
            let first = unsafe { at.read() };
            // SAFETY: and the next one.
            let second = unsafe { at.wrapping_offset(step).read() };
            *total = *total + first * *value + second * *after;
        }
    }
    if let [value] = last {
        let column = left.wrapping_offset((right.len() - 1).cast_signed() * step);
        for (row, total) in totals.iter_mut().enumerate() {
            // SAFETY: the caller promised the last element of the row too.
            let element = unsafe { column.wrapping_offset(row.cast_signed() * apart).read() };
            *total = *total + element * *value;
        }
    }
    sums.copy_from_slice(&totals);
}

/// The sums of sixteen rows, as [`eight`] reads them, eight after the other: it keeps every adder busy by itself.
///
/// # Safety
///
/// As for [`Function`].
#[allow(unsafe_code, reason = "reads a matrix compiled code points to")]
unsafe fn sixteen<T: Element, const BACK: bool>(
    left: *const T,
    apart: isize,
    right: &[T],
    sums: &mut [T],
) {
    let (first, second) = sums.split_at_mut(TOGETHER);
    // SAFETY: the caller's promise for the first eight rows.
    unsafe { eight::<T, BACK>(left, apart, right, first) };
    let left = left.wrapping_offset(TOGETHER.cast_signed() * apart);
    // SAFETY: the caller's promise for the others.
    unsafe { eight::<T, BACK>(left, apart, right, second) };
}

/// Adds each row times its element of `right` to `sums`, four rows together, so that a sum is read
/// and written once for four products.
///
/// # Safety
///
/// As for [`Function`].
#[allow(unsafe_code, reason = "reads a matrix compiled code points to")]
unsafe fn down<T: Element>(left: *const T, apart: isize, right: &[T], sums: &mut [T]) {
    let length = sums.len();
    let (groups, others) = right.as_chunks::<4>();
    for (group, values) in groups.iter().enumerate() {
        let first = left.wrapping_offset((group * 4).cast_signed() * apart);
        // SAFETY: the caller's promise.
        let [a, b, c, d] = unsafe { rows(first, apart, length) };
        add_four(sums, a, b, c, d, values);
    }
    for (row, &value) in others.iter().enumerate() {
        let first = left.wrapping_offset((groups.len() * 4 + row).cast_signed() * apart);
        // SAFETY: the caller's promise.
        let [row] = unsafe { rows(first, apart, length) };
        for (sum, &element) in sums.iter_mut().zip(row) {
            *sum = *sum + element * value;
        }
    }
}

/// Adds four rows times their `values` to `sums`. As parameters of a call of its own LLVM knows
/// that the rows are not the sums, and need not ask before every loop.
#[inline(never)]
fn add_four<T: Element>(sums: &mut [T], a: &[T], b: &[T], c: &[T], d: &[T], values: &[T; 4]) {
    let [first, second, third, fourth] = *values;
    for ((((sum, &a), &b), &c), &d) in sums.iter_mut().zip(a).zip(b).zip(c).zip(d) {
        *sum = *sum + a * first + b * second + c * third + d * fourth;
    }
}
