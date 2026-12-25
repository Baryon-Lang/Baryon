//! The kernels of the matrix product: a tile of the result, held in registers while the products
//! of one packed panel of each operand are added to it.
//!
//! There is one for each kind of vector register, chosen when the program runs, so a program
//! built for any processor uses the widest its own has. Each is the same loop, written once in
//! `kernel!`. The tile is as large as the registers allow beside the row of `right` and the element
//! of `left` being multiplied: a processor adds two vectors a cycle but takes four cycles for
//! each, so it needs eight or more sums going at once.
//!
//! None fuses a product with its sum (the [parent module](super) says why). On a processor with
//! AVX-512 the fused product takes 0.7 of the time, on one with AVX2 0.95.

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
    /// The function for a tile of each number of registers across, from 1. Numbers past `across`
    /// are never called.
    functions: [Function<T>; MOST_ACROSS],
}

/// Where a kernel reads the elements of `left` for one tile: the one for its row `r` at step `s`
/// is `r * row + s * step` elements after `data`.
#[derive(Clone, Copy)]
pub(super) struct Left<T> {
    /// The element for the first row at the first step.
    pub(super) data: *const T,
    /// The elements from one row of the tile to the next: 1 in a packed panel.
    pub(super) row: usize,
    /// The elements from one step to the next: the rows of a tile in a packed panel, and 1 in a
    /// matrix read where it lies.
    pub(super) step: usize,
}

/// A kernel's function: where `left` lies, the packed panel of `right`, the tile's first entry, the
/// elements from one of its rows to the next, and whether the tile starts from zero.
type Function<T> = unsafe fn(Left<T>, &[T], *mut T, usize, bool);

impl<T> Kernel<T> {
    /// The columns of a whole tile, and of a panel of `right`.
    pub(super) fn columns(&self) -> usize {
        self.lanes * self.across
    }

    /// Adds the products of `left`, `rows` elements a step, and a packed panel of `right`,
    /// `across` registers a step, to the tile at `tile`, or writes them there when `start`.
    ///
    /// # Safety
    ///
    /// The tile's `rows` rows of `across` registers, `stride` elements apart, are this thread's
    /// to read and write; with `start` they need not hold anything yet. `across` is from 1 to
    /// the kernel's own. `left` holds an element for each of the `rows` rows at each step of
    /// `right`, which nothing writes meanwhile.
    #[allow(unsafe_code, reason = "writes the tile through a pointer")]
    #[inline]
    pub(super) unsafe fn run(
        &self,
        left: Left<T>,
        right: &[T],
        across: usize,
        tile: *mut T,
        stride: usize,
        start: bool,
    ) {
        // SAFETY: the caller's promise for the tile and `left`; the kernel was chosen for a processor that
        // has its registers.
        unsafe { (self.functions[across - 1])(left, right, tile, stride, start) }
    }
}

/// An element type of a matrix product.
pub(crate) trait Element: Copy + Default + Send + Sync {
    /// The kernel of the widest registers this processor has, of at most `most` bytes. The
    /// tests ask for the narrower ones; a program for any.
    fn kernel(most: usize) -> Kernel<Self>;
}

/// Defines the kernel `$name` for elements `$element` in registers of `$lanes`, with a tile of
/// `$rows` rows, each numbered after the colon, and `ACROSS` registers across, from the
/// instructions that load, store, fill, add and multiply one register.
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
        unsafe fn $name<const ACROSS: usize>(
            left: Left<$element>,
            right: &[$element],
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
            let (right, _) = right.as_chunks::<$lanes>();
            let (right, _) = right.as_chunks::<ACROSS>();
            for (step, right) in right.iter().enumerate() {
                let left_at = left.data.wrapping_add(step * left.step);
                let mut line = [zero; ACROSS];
                for (line, elements) in line.iter_mut().zip(right) {
                    // SAFETY: `elements` are as many as the register holds.
                    *line = unsafe { $load(elements.as_ptr()) };
                }
                // Row by row without a loop: LLVM leaves a loop over the rows rolled on arm64, and
                // the sums would then go through memory at every step.
                $(
                    // SAFETY: `left` holds an element for this row at this step.
                    let element = unsafe { *left_at.wrapping_add($row * left.row) };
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
    use super::{Element, Kernel, Left};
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
                functions: [$name::<1>, $name::<2>, $name::<3>],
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
    }
}

/// The kernels of arm64, whose 32 registers of 128 bits every such processor has.
#[cfg(target_arch = "aarch64")]
mod registers {
    use super::{Element, Kernel, Left};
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
                functions: [double::<1>, double::<2>, double::<3>],
            }
        }
    }

    impl Element for f32 {
        fn kernel(_: usize) -> Kernel<Self> {
            Kernel {
                rows: 8,
                lanes: 4,
                across: 3,
                functions: [single::<1>, single::<2>, single::<3>],
            }
        }
    }
}
