//! A matrix times a vector, `matrix @ vector`, and with the matrix turned, `vector @ matrix`.
//!
//! The matrix is read once, so copying it into panels as the [parent module](super) does for two
//! matrices would take longer than the work. The [kernels](super::lines) read it where it lies. A
//! matrix whose columns are contiguous, as the transpose of one whose rows are, goes row by row of
//! its memory too: a column times its number of the vector, added to all sums. A matrix that skips
//! elements both ways is read a few rows at a time, without wide registers.

use super::lines::{Lines, TOGETHER, few};
use super::{Element, Matrix, each};
use crate::parallel::Apart;

/// The products from which the cores share the rows of a matrix: about 20 microseconds of work on
/// one, where starting the threads takes 10 to 15. A matrix of `f64` this large fills a second
/// cache of a megabyte, and from there on AVX's registers are as fast as AVX-512's or faster.
const SHARED: usize = 131_072;
/// The products from which AVX-512's registers repay what it takes a processor to wake them.
const LEAST_WIDE: usize = 400;
/// The products from which they share columns, where one core alone reads memory faster.
const SHARED_COLUMNS: usize = 500_000;
/// The fewest sums a core takes together where the columns are contiguous. Narrower strips leave
/// more of each column to be fetched from memory again.
const STRIP: usize = 256;
/// The most rows that [`Lines::double`] sums.
const MOST_ROWS: usize = 16;

/// A matrix and a vector being multiplied.
struct Product<'vector, T> {
    /// The matrix.
    left: Matrix<T>,
    /// The vector, as long as the matrix has columns.
    right: &'vector [T],
    /// The kernels for this processor.
    lines: Lines<T>,
}

/// `result = left @ right`, where `right` is a vector whose elements are `step` elements apart and
/// `shape` the rows of `left` and its columns. The entries of `result` are contiguous.
///
/// Cost: as many products and sums as `left` has elements, on every core for a large matrix.
///
/// # Safety
///
/// As for [`product`](super::product).
#[allow(
    unsafe_code,
    reason = "reads and writes arrays compiled code points to"
)]
pub(super) unsafe fn product<T: Element>(
    left: Matrix<T>,
    right: *const T,
    step: isize,
    result: *mut T,
    shape: [usize; 2],
) {
    let wide = (LEAST_WIDE..SHARED).contains(&shape[0].saturating_mul(shape[1]));
    let most = if wide { 64 } else { 32 };
    // SAFETY: the caller's promise, passed on.
    unsafe { product_with(T::lines(most), left, right, step, result, shape) };
}

/// [`product`] with the kernels `lines`, which this processor has the registers for.
///
/// # Safety
///
/// As for [`product`].
#[allow(
    unsafe_code,
    reason = "reads and writes arrays compiled code points to"
)]
pub(super) unsafe fn product_with<T: Element>(
    lines: Lines<T>,
    left: Matrix<T>,
    right: *const T,
    step: isize,
    result: *mut T,
    [rows, inner]: [usize; 2],
) {
    let mut copy = Vec::new();
    let right = if step == 1 {
        // SAFETY: the caller promised `inner` elements, and these are contiguous.
        unsafe { std::slice::from_raw_parts(right, inner) }
    } else {
        copy.extend((0..inner).map(|place| {
            let at = right.wrapping_offset(place.cast_signed() * step);
            // SAFETY: the caller promised this element.
            unsafe { at.read() }
        }));
        &copy
    };
    let product = Product { left, right, lines };
    let products = rows.saturating_mul(inner);
    let (shared, height) = if left.row_stride != 1 || left.column_stride.abs() == 1 {
        // Few rows are cut into smaller blocks, so that every core gets some. Each holds as many
        // as a kernel sums together, since a block with a few more would read rows twice.
        let height = if rows < 4 * MOST_ROWS {
            if rows < 32 { lines.rows } else { 8 }
        } else {
            (rows / MOST_ROWS / MOST_ROWS * MOST_ROWS).clamp(MOST_ROWS, STRIP)
        };
        (products >= SHARED, height)
    } else {
        let shared = products >= SHARED_COLUMNS && rows > STRIP;
        (shared, STRIP.max(rows.div_ceil(8)))
    };
    // SAFETY: the result's entries are the caller's to write, and zero is a float.
    unsafe { result.write_bytes(0, rows) };
    if !shared {
        // SAFETY: the entries hold zeros by now and are the caller's.
        let sums = unsafe { std::slice::from_raw_parts_mut(result, rows) };
        // SAFETY: the caller promised every element of `left`.
        return unsafe { product.block(0, sums) };
    }
    let result = Apart::new(result);
    each(true, rows.div_ceil(height), |block| {
        let top = block * height;
        let first = result.address().wrapping_add(top);
        // SAFETY: the entries hold zeros by now and are the caller's, and each block has its own.
        let sums = unsafe { std::slice::from_raw_parts_mut(first, height.min(rows - top)) };
        // SAFETY: the caller promised every element of `left`.
        unsafe { product.block(top, sums) };
    });
}

impl<T: Element> Product<'_, T> {
    /// Sets `sums`, which holds zeros, to the entries of the result from row `top` on.
    ///
    /// # Safety
    ///
    /// The matrix holds those rows, and nothing writes them meanwhile.
    #[allow(unsafe_code, reason = "reads a matrix compiled code points to")]
    unsafe fn block(&self, top: usize, sums: &mut [T]) {
        if self.left.column_stride.abs() == 1 {
            // SAFETY: the caller's promise.
            return unsafe { self.along(top, sums) };
        }
        if self.left.row_stride == 1 {
            let first = self.left.at(top, 0);
            // SAFETY: the caller's promise: each column is a contiguous line of the function's.
            return unsafe { (self.lines.down)(first, self.left.column_stride, self.right, sums) };
        }
        let strides = [self.left.row_stride, self.left.column_stride];
        for (group, sums) in sums.chunks_mut(TOGETHER).enumerate() {
            let first = self.left.at(top + group * TOGETHER, 0);
            // SAFETY: the caller's promise, for as many rows as `sums` has entries.
            unsafe { few(first, strides, self.right, sums) };
        }
    }

    /// [`Product::block`] of a matrix whose rows are contiguous, or are when read backwards.
    ///
    /// # Safety
    ///
    /// As for [`Product::block`].
    #[allow(unsafe_code, reason = "reads a matrix compiled code points to")]
    unsafe fn along(&self, top: usize, sums: &mut [T]) {
        let (apart, rows, count) = (self.left.row_stride, self.lines.rows, sums.len());
        let step = self.left.column_stride;
        let back = usize::from(step < 0);
        let (single, double) = (self.lines.single[back], self.lines.double[back]);
        if count < rows {
            // SAFETY: the caller's promise; `sums` has an entry for each of these few rows.
            unsafe { few(self.left.at(top, 0), [apart, step], self.right, sums) };
            return;
        }
        let mut done = 0;
        for sums in sums.chunks_exact_mut(2 * rows) {
            // SAFETY: the caller's promise, for as many rows as `sums` has entries.
            unsafe { double(self.left.at(top + done, 0), apart, self.right, sums) };
            done += 2 * rows;
        }
        if count - done >= rows {
            let sums = &mut sums[done..done + rows];
            // SAFETY: the caller's promise, for as many rows as `sums` has entries.
            unsafe { single(self.left.at(top + done, 0), apart, self.right, sums) };
            done += rows;
        }
        if done < count {
            // The last rows with some before them, whose sums come out the same again.
            let first = count - rows;
            let sums = &mut sums[first..];
            // SAFETY: the caller's promise, for as many rows as `sums` has entries.
            unsafe { single(self.left.at(top + first, 0), apart, self.right, sums) };
        }
    }
}
