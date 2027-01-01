//! The kernels of the matrix product: a tile of the result, held in registers while the products
//! of one panel of each operand are added to it.
//!
//! There is one for each kind of vector register, chosen when the program runs, so a program
//! built for any processor uses the widest its own has. Each is the same loop, written once in
//! `kernel!`. The tile is as large as the registers allow beside the row of `right` and the element
//! of `left` being multiplied: a processor adds two vectors a cycle but takes four cycles for
//! each, so it needs eight or more sums going at once.
//!
//! None fuses a product with its sum (the [parent module](super) says why). On a processor with
//! AVX-512 the fused product takes 0.7 of the time, on one with AVX2 0.95.

use super::lines::{Lines, plain};
use std::ops::{Add, Mul};

/// The most elements in a tile: AVX-512's of `f32`, 8 rows of 48.
pub(super) const MOST_TILE: usize = 384;

/// The most registers across a tile.
const MOST_ACROSS: usize = 3;

/// The kernel of one kind of register for elements of type `T`.
#[derive(Clone, Copy)]
pub(crate) struct Kernel<T> {
    /// The rows of its tile.
    pub(super) rows: usize,
    /// The elements in one register.
    pub(super) lanes: usize,
    /// The registers across a whole tile.
    pub(super) across: usize,
    /// The function for a tile whose rows lie side by side in `left`, and a tile of each number of
    /// registers across, from 1. Numbers past `across` are never called.
    lines: [Function<T>; MOST_ACROSS],
    /// The same for rows of `left` that each are contiguous. They are functions of their own so
    /// that the distances within a step are constants: added up at run time they cost up to a tenth.
    in_place: [Function<T>; MOST_ACROSS],
}

/// Where a kernel reads the elements of `left` for one tile.
#[derive(Clone, Copy)]
pub(super) enum Left<T> {
    /// The elements for all rows of the tile side by side: those at the first step, and how many
    /// elements after them those at the next are. A packed panel, or a matrix where it lies.
    Lines(*const T, usize),
    /// Rows of a matrix where they lie: the element for the first row at the first step, and the
    /// elements from one row to the next. Those of one row are contiguous.
    InPlace(*const T, usize),
}

/// Where a kernel reads the elements of `right` for one tile, packed or where they lie.
#[derive(Clone, Copy)]
pub(super) struct Right<T> {
    /// The elements at the first step, side by side for every column of the tile.
    pub(super) data: *const T,
    /// The elements from those of one step to those of the next.
    pub(super) next: usize,
    /// The registers they fill.
    pub(super) across: usize,
    /// The steps: the products that are added to each entry.
    pub(super) steps: usize,
}

/// A kernel's function: the first element of `left`, the elements from one of its steps to the next,
/// or from one of its rows to the next if each is contiguous, `right`, the tile's first entry, the
/// elements from one of its rows to the next, and whether the tile starts from zero.
type Function<T> = unsafe fn(*const T, usize, Right<T>, *mut T, usize, bool);

impl<T: Copy> Kernel<T> {
    /// The columns of a whole tile, and of a panel of `right`.
    pub(super) fn columns(&self) -> usize {
        self.lanes * self.across
    }

    /// Adds the products of `left`, `rows` elements a step, and of `right` to the tile at `tile`, or
    /// writes them there when `start`.
    ///
    /// # Safety
    ///
    /// The tile's `rows` rows of `right.across` registers, `stride` elements apart, are this
    /// thread's to read and write; with `start` they need not hold anything yet. `right.across` is
    /// from 1 to the kernel's own. `left` holds an element for each of the `rows` rows at each step,
    /// `right` whole registers, and nothing writes them meanwhile.
    #[allow(unsafe_code, reason = "writes the tile through a pointer")]
    #[inline]
    pub(super) unsafe fn run(
        &self,
        left: Left<T>,
        right: Right<T>,
        tile: *mut T,
        stride: usize,
        start: bool,
    ) {
        let (function, data, apart) = match left {
            Left::Lines(data, next) => (self.lines[right.across - 1], data, next),
            Left::InPlace(data, apart) => (self.in_place[right.across - 1], data, apart),
        };
        // SAFETY: the caller's promise for the tile and `left`; the kernel was chosen for a
        // processor that has its registers.
        unsafe { function(data, apart, right, tile, stride, start) }
    }
}

/// An element type of a matrix product.
pub(crate) trait Element:
    Copy + Default + Send + Sync + Add<Output = Self> + Mul<Output = Self>
{
    /// The kernel of the widest registers this processor has, of at most `most` bytes. The
    /// tests ask for the narrower ones; a program for any.
    fn kernel(most: usize) -> Kernel<Self>;

    /// The same for the kernels of a matrix times a vector.
    fn lines(_most: usize) -> Lines<Self> {
        plain()
    }
}

/// Defines the kernel `$name` for elements `$element` in registers of `$lanes`, with a tile of
/// `$rows` rows, each numbered after the colon, and `ACROSS` registers across, from the
/// instructions that load, store, fill, add and multiply one register. `LINES` says whether the rows
/// of `left` lie side by side, its steps `apart` elements from each other, or its rows do.
macro_rules! kernel {
    (
        $(#[$attribute:meta])*
        $name:ident, $element:ty, $lanes:literal, $rows:literal: $($row:literal)+,
        $load:ident, $store:ident, $splat:ident, $add:ident, $multiply:ident
    ) => {
        /// The kernel of these registers, as [`Kernel::run`] describes it.
        ///
        /// # Safety
        ///
        /// As for [`Kernel::run`], on a processor that has the registers.
        $(#[$attribute])*
        #[allow(unsafe_code, reason = "vector loads and stores go through pointers")]
        // On arm64 these registers need no feature, and there these calls are unsafe.
        #[allow(unused_unsafe, reason = "arithmetic is safe where the feature is enabled")]
        unsafe fn $name<const LINES: bool, const ACROSS: usize>(
            left: *const $element,
            apart: usize,
            right: Right<$element>,
            tile: *mut $element,
            stride: usize,
            start: bool,
        ) {
            // SAFETY: the function's own promise: the processor has the registers.
            let zero = unsafe { $splat(0.0) };
            let mut sums = [[zero; ACROSS]; $rows];
            if !start {
                for (row, sums) in sums.iter_mut().enumerate() {
                    for (place, sum) in sums.iter_mut().enumerate() {
                        let at = tile.wrapping_add(row * stride + place * $lanes);
                        // SAFETY: the register's elements lie in the tile, the caller's to read.
                        *sum = unsafe { $load(at) };
                    }
                }
            }
            let (row, next) = if LINES { (1, apart) } else { (apart, 1) };
            for step in 0..right.steps {
                let left = left.wrapping_add(step * next);
                let elements = right.data.wrapping_add(step * right.next);
                let mut line = [zero; ACROSS];
                for (place, line) in line.iter_mut().enumerate() {
                    let at = elements.wrapping_add(place * $lanes);
                    // SAFETY: `right` holds whole registers at this step.
                    *line = unsafe { $load(at) };
                }
                // Row by row without a loop: LLVM leaves a loop over the rows rolled on arm64, and
                // the sums would then go through memory at every step.
                $(
                    // SAFETY: `left` holds an element for this row at this step.
                    let element = unsafe { *left.wrapping_add($row * row) };
                    // SAFETY: as for `zero`.
                    let element = unsafe { $splat(element) };
                    for (sum, line) in sums[$row].iter_mut().zip(line) {
                        // SAFETY: as for `zero`.
                        let product = unsafe { $multiply(element, line) };
                        // SAFETY: as for `zero`.
                        *sum = unsafe { $add(*sum, product) };
                    }
                )+
            }
            for (row, sums) in sums.iter().enumerate() {
                for (place, sum) in sums.iter().enumerate() {
                    let at = tile.wrapping_add(row * stride + place * $lanes);
                    // SAFETY: the register's elements lie in the tile, the caller's to write.
                    unsafe { $store(at, *sum) };
                }
            }
        }
    };
}

/// The kernels of x86-64.
#[cfg(target_arch = "x86_64")]
mod registers {
    use super::super::lines::{
        Lines, plain,
        wide::{DOUBLE_256, DOUBLE_512, SINGLE_256},
    };
    use super::{Element, Kernel, Right};
    use std::arch::x86_64::{
        _mm_add_pd, _mm_add_ps, _mm_loadu_pd, _mm_loadu_ps, _mm_mul_pd, _mm_mul_ps, _mm_set1_pd,
        _mm_set1_ps, _mm_storeu_pd, _mm_storeu_ps, _mm256_add_pd, _mm256_add_ps, _mm256_loadu_pd,
        _mm256_loadu_ps, _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps,
        _mm256_storeu_pd, _mm256_storeu_ps, _mm512_add_pd, _mm512_add_ps, _mm512_loadu_pd,
        _mm512_loadu_ps, _mm512_mul_pd, _mm512_mul_ps, _mm512_set1_pd, _mm512_set1_ps,
        _mm512_storeu_pd, _mm512_storeu_ps,
    };

    kernel! {
        #[target_feature(enable = "avx512f")]
        double_512, f64, 8, 8: 0 1 2 3 4 5 6 7,
        _mm512_loadu_pd, _mm512_storeu_pd, _mm512_set1_pd, _mm512_add_pd, _mm512_mul_pd
    }
    kernel! {
        #[target_feature(enable = "avx512f")]
        single_512, f32, 16, 8: 0 1 2 3 4 5 6 7,
        _mm512_loadu_ps, _mm512_storeu_ps, _mm512_set1_ps, _mm512_add_ps, _mm512_mul_ps
    }
    kernel! {
        #[target_feature(enable = "avx")]
        double_256, f64, 4, 6: 0 1 2 3 4 5,
        _mm256_loadu_pd, _mm256_storeu_pd, _mm256_set1_pd, _mm256_add_pd, _mm256_mul_pd
    }
    kernel! {
        #[target_feature(enable = "avx")]
        single_256, f32, 8, 6: 0 1 2 3 4 5,
        _mm256_loadu_ps, _mm256_storeu_ps, _mm256_set1_ps, _mm256_add_ps, _mm256_mul_ps
    }
    kernel! {
        double_128, f64, 2, 4: 0 1 2 3,
        _mm_loadu_pd, _mm_storeu_pd, _mm_set1_pd, _mm_add_pd, _mm_mul_pd
    }
    kernel! {
        single_128, f32, 4, 4: 0 1 2 3,
        _mm_loadu_ps, _mm_storeu_ps, _mm_set1_ps, _mm_add_ps, _mm_mul_ps
    }

    /// A kernel of the function `$name`, for tiles of `$rows` rows, `$across` registers of
    /// `$lanes` across.
    macro_rules! of {
        ($name:ident, $rows:literal, $across:literal, $lanes:literal) => {
            Kernel {
                rows: $rows,
                lanes: $lanes,
                across: $across,
                lines: [$name::<true, 1>, $name::<true, 2>, $name::<true, 3>],
                in_place: [$name::<false, 1>, $name::<false, 2>, $name::<false, 3>],
            }
        };
    }

    /// Whether this processor has registers of `size` bytes, no more than `most`, which the
    /// caller asks for.
    fn wide(size: usize, most: usize) -> bool {
        size <= most
            && match size {
                64 => std::arch::is_x86_feature_detected!("avx512f"),
                _ => std::arch::is_x86_feature_detected!("avx"),
            }
    }

    impl Element for f64 {
        fn kernel(most: usize) -> Kernel<Self> {
            if wide(64, most) {
                of!(double_512, 8, 3, 8)
            } else if wide(32, most) {
                of!(double_256, 6, 2, 4)
            } else {
                of!(double_128, 4, 2, 2)
            }
        }

        fn lines(most: usize) -> Lines<Self> {
            if wide(64, most) {
                DOUBLE_512
            } else if wide(32, most) {
                DOUBLE_256
            } else {
                plain()
            }
        }
    }

    impl Element for f32 {
        fn kernel(most: usize) -> Kernel<Self> {
            if wide(64, most) {
                of!(single_512, 8, 3, 16)
            } else if wide(32, most) {
                of!(single_256, 6, 2, 8)
            } else {
                of!(single_128, 4, 2, 4)
            }
        }

        fn lines(most: usize) -> Lines<Self> {
            if wide(32, most) { SINGLE_256 } else { plain() }
        }
    }
}

/// The kernels of arm64, whose 32 registers of 128 bits every such processor has.
#[cfg(target_arch = "aarch64")]
mod registers {
    use super::{Element, Kernel, Right};
    use std::arch::aarch64::{
        vaddq_f32, vaddq_f64, vdupq_n_f32, vdupq_n_f64, vld1q_f32, vld1q_f64, vmulq_f32, vmulq_f64,
        vst1q_f32, vst1q_f64,
    };

    kernel! {
        double, f64, 2, 8: 0 1 2 3 4 5 6 7,
        vld1q_f64, vst1q_f64, vdupq_n_f64, vaddq_f64, vmulq_f64
    }
    kernel! {
        single, f32, 4, 8: 0 1 2 3 4 5 6 7,
        vld1q_f32, vst1q_f32, vdupq_n_f32, vaddq_f32, vmulq_f32
    }

    impl Element for f64 {
        fn kernel(_: usize) -> Kernel<Self> {
            Kernel {
                rows: 8,
                lanes: 2,
                across: 3,
                lines: [double::<true, 1>, double::<true, 2>, double::<true, 3>],
                in_place: [double::<false, 1>, double::<false, 2>, double::<false, 3>],
            }
        }
    }

    impl Element for f32 {
        fn kernel(_: usize) -> Kernel<Self> {
            Kernel {
                rows: 8,
                lanes: 4,
                across: 3,
                lines: [single::<true, 1>, single::<true, 2>, single::<true, 3>],
                in_place: [single::<false, 1>, single::<false, 2>, single::<false, 3>],
            }
        }
    }
}
