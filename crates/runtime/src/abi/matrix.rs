//! `@` of two matrices, for a program built without `--blas` (roadmap 3.10.15). The work is
//! [`matrix::product`](crate::matrix::product).

use crate::matrix::{Matrix, product};

/// Defines the exported product of matrices of `$element`.
macro_rules! exported {
    ($(#[$documentation:meta])* $name:ident, $element:ty) => {
        $(#[$documentation])*
        #[allow(unsafe_code, reason = "exported to compiled code")]
        #[allow(clippy::too_many_arguments, reason = "compiled code passes three matrices by value")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            left: *const $element,
            left_row_stride: i64,
            left_column_stride: i64,
            right: *const $element,
            right_row_stride: i64,
            right_column_stride: i64,
            result: *mut $element,
            result_stride: i64,
            rows: i64,
            inner: i64,
            columns: i64,
        ) {
            let left = matrix(left, left_row_stride, left_column_stride);
            let right = matrix(right, right_row_stride, right_column_stride);
            let shape = [rows, inner, columns].map(length);
            // SAFETY: the caller's promise, passed on.
            unsafe { product(left, right, result, length(result_stride), shape) };
        }
    };
}

exported! {
    /// `result = left @ right` for two `f64` matrices: `left` of `rows` × `inner` elements, `right`
    /// of `inner` × `columns`, and `result` the new `rows` × `columns` array the product goes into.
    /// Each matrix is given by the address of its first element and its strides, in elements; the
    /// columns of `result` are contiguous.
    ///
    /// Each entry has the bits of adding its products in order from the first, on any processor and
    /// any number of cores.
    ///
    /// Cost: `rows * inner * columns` products and sums, up to eight at once and on every core when
    /// there are millions; and copies of parts of the operands, in memory of its own.
    ///
    /// # Safety
    ///
    /// Every element the lengths and strides reach from `left` and `right` is an initialized `f64`
    /// that nothing writes during the call, and the entries of `result` are writable memory that
    /// nothing else reads or writes during it. The lengths and `result_stride` are not negative.
    ///
    /// # Example
    ///
    /// ```
    /// let (left, right) = ([1.0_f64, 2.0, 3.0, 4.0], [5.0_f64, 6.0, 7.0, 8.0]);
    /// let mut result = [0.0_f64; 4];
    /// // SAFETY: each matrix holds 2 × 2 elements in rows.
    /// unsafe {
    ///     runtime::baryon_rt_multiply_matrices_f64(
    ///         left.as_ptr(), 2, 1, right.as_ptr(), 2, 1, result.as_mut_ptr(), 2, 2, 2, 2,
    ///     );
    /// }
    /// assert_eq!(result, [19.0, 22.0, 43.0, 50.0]);
    /// ```
    baryon_rt_multiply_matrices_f64, f64
}

exported! {
    /// `result = left @ right` for two `f32` matrices, as [`baryon_rt_multiply_matrices_f64`]
    /// multiplies `f64` ones, twice as many elements at once.
    ///
    /// # Safety
    ///
    /// As for [`baryon_rt_multiply_matrices_f64`], with `f32` elements.
    baryon_rt_multiply_matrices_f32, f32
}

/// The matrix at `data` with these strides. A pointer has 64 bits on every processor Baryon
/// builds for, so a stride always fits.
fn matrix<T>(data: *const T, row_stride: i64, column_stride: i64) -> Matrix<T> {
    let stride = |value: i64| isize::try_from(value).unwrap_or(0);
    Matrix {
        data,
        row_stride: stride(row_stride),
        column_stride: stride(column_stride),
    }
}

/// A length, which is never negative, as the runtime counts.
fn length(value: i64) -> usize {
    usize::try_from(value).unwrap_or(0)
}
