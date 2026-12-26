//! The reductions along one axis of a large array that compiled code calls. The work is
//! [`Lines::reduce`](crate::along::Lines::reduce).

use crate::along::{Axis, Lines, Real, Reduction};

/// Defines the exported reduction of arrays of `$element`.
macro_rules! exported {
    ($(#[$documentation:meta])* $name:ident, $element:ty) => {
        $(#[$documentation])*
        #[allow(unsafe_code, reason = "exported to compiled code")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            data: *const $element,
            rank: i32,
            lengths: *const i64,
            strides: *const i64,
            axis: i32,
            reduction: i32,
            divisor: $element,
            result: *mut $element,
        ) {
            // SAFETY: the caller's promise, passed on.
            unsafe { reduce(data, (rank, lengths, strides), axis, (reduction, divisor), result) };
        }
    };
}

exported! {
    /// Writes one number for each line of `f64` elements along dimension `axis` of an array into
    /// `result`, in row-major order of the other dimensions: the sum when `reduction` is 0, the
    /// smallest element when it is 1, the largest when it is 2, the sum of the squared distances
    /// from the mean when it is 3, and the square root of that when it is 4. Both sums are divided
    /// by `divisor`, before the root: 1 keeps them.
    ///
    /// The bits are `NumPy`'s, on any number of cores: a line along the axis whose elements lie
    /// closest together is added in the pairwise tree of [`baryon_rt_sum_f64`], and any other one
    /// element at a time. The squares are added as a new array of them would be, in the tree along
    /// the last axis. A NaN in a line makes its smallest and largest a NaN.
    ///
    /// Cost: one pass over the array, or two for the squares, on every core from 524,288 elements,
    /// or half as many for the smallest, the largest and the squares.
    /// It takes no memory that grows with the array.
    ///
    /// # Safety
    ///
    /// `lengths` and `strides` point to `rank` numbers each, `axis` is one of the dimensions, and
    /// every element the lengths and strides, in elements, reach from `data` is an initialized
    /// `f64` that nothing writes during the call. `result` is writable memory for one `f64` a line
    /// that nothing else reads or writes during it.
    ///
    /// # Example
    ///
    /// ```
    /// let matrix = [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0];
    /// let mut largest = [0.0_f64; 2];
    /// // SAFETY: the matrix holds 2 rows of 3 elements, and `largest` an element for each.
    /// unsafe {
    ///     runtime::baryon_rt_reduce_lines_f64(
    ///         matrix.as_ptr(), 2, [2, 3].as_ptr(), [3, 1].as_ptr(), 1, 2, 1.0,
    ///         largest.as_mut_ptr(),
    ///     );
    /// }
    /// assert_eq!(largest, [3.0, 6.0]);
    /// ```
    ///
    /// [`baryon_rt_sum_f64`]: crate::baryon_rt_sum_f64
    baryon_rt_reduce_lines_f64, f64
}

exported! {
    /// The reductions of [`baryon_rt_reduce_lines_f64`] for `f32` elements.
    ///
    /// # Safety
    ///
    /// As for [`baryon_rt_reduce_lines_f64`], with `f32` elements.
    baryon_rt_reduce_lines_f32, f32
}

/// The reduction that number `reduction` names, its sums divided by `divisor`, of the lines along
/// dimension `axis` of the array at `data`, whose rank, lengths and strides are `shape`, into
/// `result`.
///
/// # Safety
///
/// As for [`baryon_rt_reduce_lines_f64`].
#[allow(
    unsafe_code,
    reason = "reads and writes arrays compiled code points to"
)]
unsafe fn reduce<T: Real>(
    data: *const T,
    (rank, lengths, strides): (i32, *const i64, *const i64),
    axis: i32,
    (reduction, divisor): (i32, T),
    result: *mut T,
) {
    let rank = usize::try_from(rank).unwrap_or(0);
    let axis = usize::try_from(axis).unwrap_or(0);
    let reduction = match reduction {
        0 => Reduction::Sum,
        1 => Reduction::Min,
        2 => Reduction::Max,
        3 => Reduction::Squares,
        _ => Reduction::Root,
    };
    // SAFETY: the caller guarantees `rank` lengths.
    let lengths = unsafe { std::slice::from_raw_parts(lengths, rank) };
    // SAFETY: the caller guarantees `rank` strides.
    let strides = unsafe { std::slice::from_raw_parts(strides, rank) };
    let dimensions: Vec<Axis> = lengths
        .iter()
        .zip(strides)
        .map(|(&length, &stride)| Axis {
            length: usize::try_from(length).unwrap_or(0),
            stride: isize::try_from(stride).unwrap_or(0),
        })
        .collect();
    let Some((before, [along, after @ ..])) = dimensions.split_at_checked(axis) else {
        return;
    };
    let others = before.iter().chain(after);
    let count = others.map(|other| other.length).product();
    // SAFETY: the caller guarantees every element of the array.
    let lines = unsafe { Lines::new(data, *along, before, after) };
    // SAFETY: the caller guarantees `count` writable elements that nothing else uses.
    lines.reduce(reduction, divisor, unsafe {
        std::slice::from_raw_parts_mut(result, count)
    });
}
