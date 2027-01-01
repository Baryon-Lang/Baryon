//! The matrix product `left @ right` of two `f32` or `f64` matrices, for programs built without
//! `--blas` (decision 0040, roadmap 3.10.15), and of a matrix and a [vector] in every program
//! (roadmap 3.10.47).
//!
//! # The bits
//!
//! Every entry of the result adds its products one at a time from the first, starting at 0 and
//! rounding each product and each sum, as three loops written by hand do. So the result has the
//! same bits whatever the size of the blocks, the number of cores and the processor. That is
//! also why the kernels never fuse a product with its sum into one rounding: not every processor
//! can, and those that cannot would give other bits.
//!
//! # The speed
//!
//! Three loops read a column of `right` from a new cache line at every step, or, by rows, read
//! and write the row of the result at every step. This does neither (Goto and van de Geijn,
//! "Anatomy of high-performance matrix multiplication", 2008):
//!
//! - `right` is taken [`DEPTH`] rows at a time and copied into panels as wide as the kernel, in
//!   the order the kernel reads it. `left` is copied the same way, a block of rows at a time.
//! - The [kernel](kernels) computes a small tile of the result, keeping it in registers over the
//!   whole depth.
//! - A result no wider than one panel uses each copied element of `left` once, which does not pay
//!   for the copy, so there the kernel reads the rows of `left` where they lie.
//! - The tiles of a large product are shared among the cores.
//!
//! The copies also make a transposed or strided operand cost what a contiguous one does. Where the
//! elements that a kernel reads in one step lie side by side already, and one step's near the last
//! one's, as in `a.T @ a` of a matrix of few columns, nothing is copied.
//!
//! The product of a matrix with its own transpose, as in the normal equations of a fit, is the
//! same on both sides of its diagonal, bits included: entry `(i, j)` adds the products of entry
//! `(j, i)` with their factors exchanged. Only the registers that reach the diagonal or lie right of
//! it are computed, and the rest is copied from them.

mod kernels;
mod lines;
mod pack;
#[cfg(test)]
mod tests;
mod vector;

use crate::parallel::{Apart, Chunk, run};
pub(crate) use kernels::Element;
use kernels::{Kernel, Left, MOST_TILE, Right};
use pack::{in_place, pack, room};
use std::mem::MaybeUninit;

/// How many rows of `right`, and columns of `left`, one pass takes: a panel of them fits the
/// first cache beside the tile. 256 and 384 measured the same.
const DEPTH: usize = 256;
/// The most rows of `left` copied at once, a multiple of every kernel's tile. At [`DEPTH`] columns
/// of `f64` they are 196 KB, for the second cache.
const MOST_ROWS: usize = 96;
/// The fewest rows a core is given, a multiple of every kernel's tile as well.
const LEAST_ROWS: usize = 24;
/// How many panels of `right` a core is given with a block of rows, so a wide product of few
/// rows is shared too.
const PANELS: usize = 20;
/// The products, `rows * inner * columns`, from which the work is shared among the cores. Below
/// it, waking them costs more than they save.
const SHARED: usize = 2_000_000;

/// Where a matrix's elements lie: element `(row, column)` is `row * row_stride + column *
/// column_stride` elements after `data`.
#[derive(Clone, Copy)]
pub(crate) struct Matrix<T> {
    /// The first element.
    pub(crate) data: *const T,
    /// The elements from one row to the next.
    pub(crate) row_stride: isize,
    /// The elements from one column to the next.
    pub(crate) column_stride: isize,
}

#[allow(unsafe_code, reason = "a raw pointer is `!Sync` by default")]
// SAFETY: elements are only read through a `Matrix`, and nothing writes them meanwhile
// ([`product`]'s promise).
unsafe impl<T: Sync> Sync for Matrix<T> {}

impl<T> Matrix<T> {
    /// The address of element `(row, column)`.
    fn at(self, row: usize, column: usize) -> *const T {
        let offset =
            row.cast_signed() * self.row_stride + column.cast_signed() * self.column_stride;
        self.data.wrapping_offset(offset)
    }

    /// The transpose, which lies in the same memory.
    fn transposed(self) -> Self {
        Self {
            data: self.data,
            row_stride: self.column_stride,
            column_stride: self.row_stride,
        }
    }
}

/// What every core works on at one step: the operands, the result and `right`'s packed rows.
struct Pass<'pack, T> {
    /// The left operand.
    left: Matrix<T>,
    /// The right operand, where its whole panels are read where they lie.
    right: Option<Matrix<T>>,
    /// The first element of the result.
    result: *mut T,
    /// The elements from one row of the result to the next.
    stride: usize,
    /// The rows and columns of the result.
    shape: [usize; 2],
    /// The first of the rows of `right` this pass takes, and how many.
    inner: [usize; 2],
    /// Those rows, as [`pack()`] writes them, but for panels read where they lie.
    packed: &'pack [MaybeUninit<T>],
    /// The kernel for this processor.
    kernel: Kernel<T>,
    /// Whether what lies left of the diagonal is left out.
    half: bool,
}

#[allow(unsafe_code, reason = "raw pointers make `Pass` `!Sync` by default")]
// SAFETY: cores write through `result` only the entries of their
// own block of rows and panels, which no other core touches ([`product`]'s promise).
unsafe impl<T: Sync> Sync for Pass<'_, T> {}

impl<T: Element> Pass<'_, T> {
    /// Adds this pass's products to `count` rows of the result, `top` and on, over the panels
    /// `panels[0]` up to `panels[1]` of `right`.
    ///
    /// # Safety
    ///
    /// As for [`product`], and no other thread reads or writes those entries meanwhile.
    #[allow(
        unsafe_code,
        reason = "reads and writes matrices compiled code points to"
    )]
    unsafe fn block(&self, [top, count]: [usize; 2], panels: [usize; 2]) {
        let (rows, columns) = (self.kernel.rows, self.kernel.columns());
        let depth = self.inner[1];
        if let Ok(stride) = usize::try_from(self.left.row_stride)
            && self.shape[1] <= columns
            && self.left.column_stride == 1
        {
            // SAFETY: the caller's promise.
            return unsafe { self.narrow([top, count], stride) };
        }
        if self.half && (panels[1] * columns).min(self.shape[1]) <= top {
            return;
        }
        // Rows of `left` side by side in memory, a whole tile of them, are read there.
        let lies = in_place(&self.left.transposed());
        let first_copied = if lies { count / rows } else { 0 };
        let tiles = count.div_ceil(rows);
        let mut copies = room((tiles - first_copied) * rows * depth);
        for (copy, panel) in copies.chunks_exact_mut(rows * depth).enumerate() {
            let first = (first_copied + copy) * rows;
            let part = [top + first, rows.min(count - first)];
            // SAFETY: the caller promised every element of `left`.
            unsafe { pack(self.left.transposed(), self.inner, part, rows, panel) };
        }
        for panel in panels[0]..panels[1] {
            let first = panel * columns;
            let right = self.right(first);
            for tile in 0..tiles {
                let row = top + tile * rows;
                // The registers that end left of the diagonal.
                let left_out = if self.half {
                    row.saturating_sub(first) / self.kernel.lanes
                } else {
                    0
                };
                if left_out >= right.across {
                    break;
                }
                let skipped = left_out * self.kernel.lanes;
                let right = Right {
                    data: right.data.wrapping_add(skipped),
                    across: right.across - left_out,
                    ..right
                };
                let first = first + skipped;
                let left = if tile < first_copied {
                    let next = self.left.column_stride.cast_unsigned();
                    Left::Lines(self.left.at(row, self.inner[0]), next)
                } else {
                    let copy = &copies[(tile - first_copied) * rows * depth..];
                    Left::Lines(copy.as_ptr().cast(), rows)
                };
                let width = (right.across * self.kernel.lanes).min(self.shape[1] - first);
                let height = rows.min(top + count - row);
                let at = self.result.wrapping_add(row * self.stride + first);
                // SAFETY: the tile lies inside the result, in rows and panels of this block, and
                // `left` holds `rows` elements for each step.
                unsafe { self.tile(left, right, at, [height, width]) };
            }
        }
    }

    /// The panel of `right` whose first column is `first`: where it lies, if its lines do so side
    /// by side and fill their registers, or else its copy.
    fn right(&self, first: usize) -> Right<T> {
        let (width, steps) = (self.kernel.columns(), self.inner[1]);
        let count = width.min(self.shape[1] - first);
        let across = count.div_ceil(self.kernel.lanes);
        let whole = count == across * self.kernel.lanes;
        let (data, next) = match self.right {
            Some(right) if whole => {
                let next = right.row_stride.cast_unsigned();
                (right.at(self.inner[0], first), next)
            }
            _ => {
                let copy = &self.packed[first * steps..];
                (copy.as_ptr().cast(), across * self.kernel.lanes)
            }
        };
        Right {
            data,
            next,
            across,
            steps,
        }
    }

    /// [`Pass::block`] for a result of one panel at most, over the rows of `left`, `stride`
    /// elements apart, each of them contiguous. A copy of `left` would be read once only, and
    /// takes longer than the products: so the kernel reads `left` where it lies. Only the last
    /// rows, when they are fewer than a tile's, are copied, with zeros after them.
    ///
    /// # Safety
    ///
    /// As for [`Pass::block`].
    #[allow(
        unsafe_code,
        reason = "reads and writes matrices compiled code points to"
    )]
    unsafe fn narrow(&self, [top, count]: [usize; 2], stride: usize) {
        let (rows, depth, width) = (self.kernel.rows, self.inner[1], self.shape[1]);
        let right = self.right(0);
        for first in (0..count).step_by(rows) {
            let height = rows.min(count - first);
            let at = self.result.wrapping_add((top + first) * self.stride);
            let mut copy;
            let left = if height == rows {
                Left::InPlace(self.left.at(top + first, self.inner[0]), stride)
            } else {
                copy = room(rows * depth);
                let part = [top + first, height];
                // SAFETY: the caller promised every element of `left`.
                unsafe { pack(self.left.transposed(), self.inner, part, rows, &mut copy) };
                Left::Lines(copy.as_ptr().cast(), rows)
            };
            // SAFETY: the tile lies inside the result, in rows of this block, and `left` holds
            // `rows` elements for each of the `depth` steps.
            unsafe { self.tile(left, right, at, [height, width]) };
        }
    }

    /// Adds this pass's products to the tile of the result at `at`, `shape` rows and columns of
    /// it, from `left` and one panel of `right`.
    ///
    /// # Safety
    ///
    /// The tile's entries are this thread's to read and write, and `left` and `right` hold the
    /// elements of a whole tile at each step.
    #[allow(
        unsafe_code,
        clippy::inline_always,
        reason = "writes a matrix compiled code points to; as a call it costs a product of two 32 \
                  by 32 matrices 6% of its time"
    )]
    #[inline(always)]
    unsafe fn tile(&self, left: Left<T>, right: Right<T>, at: *mut T, shape: [usize; 2]) {
        let columns = right.across * self.kernel.lanes;
        let start = self.inner[0] == 0;
        if shape == [self.kernel.rows, columns] {
            // SAFETY: the tile is whole, so the kernel stays inside it.
            return unsafe { self.kernel.run(left, right, at, self.stride, start) };
        }
        // Part of a tile is computed whole beside the result, and its part copied there.
        let mut whole = [T::default(); MOST_TILE];
        let [height, width] = shape;
        for row in 0..if start { 0 } else { height } {
            let from = at.wrapping_add(row * self.stride);
            // SAFETY: the row's `width` entries are the caller's to read.
            let entries = unsafe { std::slice::from_raw_parts(from, width) };
            whole[row * columns..][..width].copy_from_slice(entries);
        }
        // SAFETY: `whole` holds the largest tile, its rows `columns` apart.
        unsafe {
            self.kernel
                .run(left, right, whole.as_mut_ptr(), columns, start);
        };
        for row in 0..height {
            let entries = &whole[row * columns..][..width];
            let to = at.wrapping_add(row * self.stride);
            // SAFETY: the row's `width` entries are the caller's to write, and `whole` is not
            // part of them.
            unsafe { to.copy_from_nonoverlapping(entries.as_ptr(), width) };
        }
    }
}

/// `result = left @ right`, where `shape` is the rows of `left`, its columns, which are `right`'s
/// rows, and the columns of `right`. The rows of the result are `stride` elements apart.
///
/// Cost: `shape[0] * shape[1] * shape[2]` products and as many sums, on every core when there are
/// [`SHARED`] or more, and room for [`DEPTH`] rows of `right` and, for each core, a block of
/// `left`.
///
/// # Safety
///
/// `left` and `right` hold the elements `shape` gives them, which nothing writes during the
/// call, and the result's entries are writable and nobody else's meanwhile. They need not hold
/// anything yet.
#[allow(
    unsafe_code,
    reason = "reads and writes matrices compiled code points to"
)]
pub(crate) unsafe fn product<T: Element>(
    left: Matrix<T>,
    right: Matrix<T>,
    result: *mut T,
    stride: usize,
    shape: [usize; 3],
) {
    // SAFETY: the caller's promise, passed on.
    unsafe { product_with(T::kernel(usize::MAX), left, right, result, stride, shape) };
}

/// [`product`] with the kernel `kernel`, which this processor has the registers for.
///
/// # Safety
///
/// As for [`product`].
#[allow(
    unsafe_code,
    reason = "reads and writes matrices compiled code points to"
)]
unsafe fn product_with<T: Element>(
    kernel: Kernel<T>,
    left: Matrix<T>,
    right: Matrix<T>,
    result: *mut T,
    stride: usize,
    shape: [usize; 3],
) {
    let [rows, inner, columns] = shape;
    if rows == 0 || columns == 0 {
        return;
    }
    if inner > 0 && columns == 1 && stride == 1 {
        // SAFETY: the caller's promise; the result is one contiguous column.
        unsafe {
            vector::product(left, right.data, right.row_stride, result, [rows, inner]);
        }
        return;
    }
    if inner > 0 && rows == 1 {
        let (matrix, step) = (right.transposed(), left.column_stride);
        // SAFETY: the caller's promise; the result is one row, which is contiguous.
        unsafe {
            vector::product(matrix, left.data, step, result, [columns, inner]);
        }
        return;
    }
    if inner == 0 {
        for row in 0..rows {
            // SAFETY: the row starts inside the result.
            let entries = unsafe { result.add(row * stride) };
            // SAFETY: its `columns` entries are the caller's to write, and zero is a float.
            unsafe { entries.write_bytes(0, columns) };
        }
        return;
    }
    let half = rows == columns
        && std::ptr::eq(left.data, right.data)
        && left.row_stride == right.column_stride
        && left.column_stride == right.row_stride;
    let shared = rows.saturating_mul(inner).saturating_mul(columns) >= SHARED;
    let width = kernel.columns();
    let panels = columns.div_ceil(width);
    // Each panel is copied as many registers wide as its columns need. Of a `right` that is read
    // where it lies, the last one is copied too if its columns leave part of one empty.
    let last = (columns - (panels - 1) * width).div_ceil(kernel.lanes) * kernel.lanes;
    let filled = (panels - 1) * width + last;
    let lies = in_place(&right);
    let copied = if lies && filled == columns { 0 } else { filled };
    let mut packed = room(copied * DEPTH.min(inner));
    for first in (0..inner).step_by(DEPTH) {
        let depth = DEPTH.min(inner - first);
        let to = Apart::new(packed.as_mut_ptr());
        let pack_right = |panel: usize| {
            let column = panel * width;
            let count = width.min(columns - column);
            let width = count.div_ceil(kernel.lanes) * kernel.lanes;
            if lies && count == width {
                return;
            }
            let to = to.address().wrapping_add(column * depth);
            // SAFETY: panel `panel` is this call's alone, and `packed` has room for all of them.
            let to = unsafe { std::slice::from_raw_parts_mut(to, width * depth) };
            // SAFETY: the caller promised every element of `right`.
            unsafe { pack(right, [first, depth], [column, count], width, to) };
        };
        each(shared, panels.div_ceil(PANELS), |group| {
            (group * PANELS..panels.min((group + 1) * PANELS)).for_each(&pack_right);
        });
        let pass = Pass {
            left,
            right: lies.then_some(right),
            result,
            stride,
            shape: [rows, columns],
            inner: [first, depth],
            packed: &packed,
            kernel,
            half,
        };
        // Few rows are cut into smaller blocks, so that every core gets some.
        let height = if shared {
            (rows / 16 / LEAST_ROWS * LEAST_ROWS).clamp(LEAST_ROWS, MOST_ROWS)
        } else {
            MOST_ROWS
        };
        let groups = panels.div_ceil(PANELS);
        each(shared, rows.div_ceil(height) * groups, |block| {
            let (top, group) = (block / groups * height, block % groups);
            let across = [group * PANELS, panels.min((group + 1) * PANELS)];
            // SAFETY: the caller's promise, and each block has its own rows and panels.
            unsafe { pass.block([top, height.min(rows - top)], across) };
        });
    }
    if half {
        // SAFETY: the result's entries are the caller's, and all on and right of the diagonal hold
        // their sums by now.
        unsafe { mirror(result, stride, rows) };
    }
}

/// Copies every entry right of the diagonal of a square matrix of `size` rows, `stride` elements
/// apart, to its place left of it, in squares that fit the first cache.
///
/// # Safety
///
/// The entries are the caller's to read and write, and those right of the diagonal hold values.
#[allow(unsafe_code, reason = "writes a matrix compiled code points to")]
unsafe fn mirror<T: Copy>(matrix: *mut T, stride: usize, size: usize) {
    /// The rows and columns of a square.
    const SQUARE: usize = 32;
    for top in (0..size).step_by(SQUARE) {
        for left in (0..=top).step_by(SQUARE) {
            for row in top..size.min(top + SQUARE) {
                for column in left..row.min(left + SQUARE) {
                    // SAFETY: the entry lies in the matrix, right of the diagonal.
                    let there = unsafe { matrix.add(column * stride + row) };
                    // SAFETY: the other holds a value, and both are the caller's.
                    let value = unsafe { there.read() };
                    // SAFETY: its place on the other side lies in the matrix too.
                    let here = unsafe { matrix.add(row * stride + column) };
                    // SAFETY: that place is the caller's to write.
                    unsafe { here.write(value) };
                }
            }
        }
    }
}

/// Calls `work` with every number below `count`, on every core when `shared`.
fn each(shared: bool, count: usize, work: impl Fn(usize) + Sync) {
    if !shared {
        return (0..count).for_each(work);
    }
    run(i64::try_from(count).unwrap_or(i64::MAX), &|chunk: Chunk| {
        for index in chunk.start..chunk.end {
            work(usize::try_from(index).unwrap_or(usize::MAX));
        }
    });
}
