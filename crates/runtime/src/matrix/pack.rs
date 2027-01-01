//! The copies of the operands that the [kernels](super::kernels) read, and where they read an
//! operand without one.

use super::Matrix;
use super::kernels::Element;
use std::mem::MaybeUninit;

/// The most bytes from one line of an operand to the next at which a kernel reads it where it
/// lies. Lines further apart share a few places of the first cache, and a page of memory holds
/// fewer than two of them.
const NEAR: isize = 2048;

/// Whether a panel of `from`, a few of its columns side by side, is read as fast where it lies as
/// copied: its rows are contiguous and near each other.
pub(super) fn in_place<T>(from: &Matrix<T>) -> bool {
    let size = size_of::<T>().cast_signed();
    from.column_stride == 1 && (0..=NEAR / size).contains(&from.row_stride)
}

/// Room for `count` elements of a copy, which hold nothing yet: clearing them would take as long as
/// the products of a small matrix.
pub(super) fn room<T>(count: usize) -> Box<[MaybeUninit<T>]> {
    Box::new_uninit_slice(count)
}

/// Copies `count` columns of `from`, `first` and on, of its rows `inner[0]` and the `inner[1]`
/// after it, into `panel`: the columns of one row side by side, `width` of them, with zeros after
/// the last, then the next row.
///
/// # Safety
///
/// `from` holds those elements, and nothing writes them meanwhile.
#[allow(unsafe_code, reason = "reads a matrix compiled code points to")]
pub(super) unsafe fn pack<T: Element>(
    from: Matrix<T>,
    inner: [usize; 2],
    [first, count]: [usize; 2],
    width: usize,
    panel: &mut [MaybeUninit<T>],
) {
    /// How many rows are copied at a time, so that a matrix whose columns are contiguous is read
    /// along them: a cache line of `f64`.
    const LINE: usize = 8;
    for (group, rows) in panel.chunks_mut(LINE * width).enumerate() {
        let top = inner[0] + group * LINE;
        if from.column_stride == 1 {
            for (row, line) in rows.chunks_exact_mut(width).enumerate() {
                // SAFETY: the caller promised these `count` elements, which are contiguous.
                let source =
                    unsafe { std::slice::from_raw_parts(from.at(top + row, first), count) };
                line[..count].write_copy_of_slice(source);
                line[count..].fill(MaybeUninit::new(T::default()));
            }
            continue;
        }
        for column in 0..width {
            for (row, line) in rows.chunks_exact_mut(width).enumerate() {
                line[column].write(if column < count {
                    // SAFETY: the caller promised this element.
                    unsafe { *from.at(top + row, first + column) }
                } else {
                    T::default()
                });
            }
        }
    }
}
