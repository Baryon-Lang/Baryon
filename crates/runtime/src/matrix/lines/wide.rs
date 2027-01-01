//! The kernels of a matrix times a vector for x86-64's wider registers.

use super::{Lines, TOGETHER};
use std::arch::x86_64::{
    __m256, __m256d, __m512d, _mm_loadu_pd, _mm_loadu_ps, _mm256_add_pd, _mm256_add_ps,
    _mm256_castpd128_pd256, _mm256_castps128_ps256, _mm256_insertf128_pd, _mm256_insertf128_ps,
    _mm256_loadu_pd, _mm256_loadu_ps, _mm256_loadu_si256, _mm256_maskload_pd, _mm256_maskload_ps,
    _mm256_mul_pd, _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_shuffle_ps,
    _mm256_storeu_pd, _mm256_storeu_ps, _mm256_unpackhi_pd, _mm256_unpackhi_ps, _mm256_unpacklo_pd,
    _mm256_unpacklo_ps, _mm512_add_pd, _mm512_castpd256_pd512, _mm512_insertf64x4, _mm512_loadu_pd,
    _mm512_mul_pd, _mm512_permutex2var_pd, _mm512_set1_pd, _mm512_setr_epi64, _mm512_storeu_pd,
    _mm512_unpackhi_pd, _mm512_unpacklo_pd,
};

/// The kernels of AVX-512 for `f64`. Nothing here calls them on a processor without it.
pub(in super::super) const DOUBLE_512: Lines<f64> = Lines {
    rows: 8,
    single: [double_512::<1, false>, double_512::<1, true>],
    double: [double_512::<2, false>, double_512::<2, true>],
    down: down_double,
};
/// The kernels of AVX for `f64`.
pub(in super::super) const DOUBLE_256: Lines<f64> = Lines {
    rows: 4,
    single: [double_256::<1, false>, double_256::<1, true>],
    double: [double_256::<2, false>, double_256::<2, true>],
    down: down_double,
};
/// The kernels of AVX for `f32`.
pub(in super::super) const SINGLE_256: Lines<f32> = Lines {
    rows: 8,
    single: [single_256::<1, false>, single_256::<1, true>],
    double: [single_256::<2, false>, single_256::<2, true>],
    down: down_single,
};

/// Defines the kernel `$name`, which sums `GROUPS` times `$lanes` rows of `$element`, in
/// blocks of `$columns` columns that `$turned` reads, a register a column, from the
/// instructions that load, store, fill, add and multiply one register.
macro_rules! kernel {
    (
        $feature:literal, $name:ident, $element:ty, $lanes:literal, $columns:literal,
        $turned:ident, $load:ident, $store:ident, $splat:ident, $add:ident, $multiply:ident
    ) => {
        /// The sums of `GROUPS` registers of rows, each read forwards or `BACK`wards.
        ///
        /// # Safety
        ///
        /// As for [`Function`](super::Function).
        #[allow(unsafe_code, reason = "vector loads and stores go through pointers")]
        #[target_feature(enable = $feature)]
        unsafe fn $name<const GROUPS: usize, const BACK: bool>(
            left: *const $element,
            apart: isize,
            right: &[$element],
            sums: &mut [$element],
        ) {
            let mut totals = [$splat(0.0); GROUPS];
            let (blocks, others) = right.as_chunks::<$columns>();
            for (block, values) in blocks.iter().enumerate() {
                let first = if BACK {
                    left.wrapping_sub((block + 1) * $columns - 1)
                } else {
                    left.wrapping_add(block * $columns)
                };
                let mut lines = [[$splat(0.0); $columns]; GROUPS];
                for (group, lines) in lines.iter_mut().enumerate() {
                    let row = (group * $lanes).cast_signed();
                    // SAFETY: the block's columns of these rows lie in the matrix.
                    *lines = unsafe { $turned(first.wrapping_offset(row * apart), apart) };
                }
                for (place, &value) in values.iter().enumerate() {
                    let value = $splat(value);
                    let place = if BACK { $columns - 1 - place } else { place };
                    for (total, lines) in totals.iter_mut().zip(&lines) {
                        *total = $add(*total, $multiply(lines[place], value));
                    }
                }
            }
            let done = blocks.len() * $columns;
            for (place, &value) in others.iter().enumerate() {
                let column = (done + place).cast_signed();
                let first = left.wrapping_offset(if BACK { -column } else { column });
                for (group, total) in totals.iter_mut().enumerate() {
                    let mut line = [0.0; $lanes];
                    for (lane, element) in line.iter_mut().enumerate() {
                        let row = (group * $lanes + lane).cast_signed();
                        // SAFETY: the element lies in the matrix, in one of its last columns.
                        *element = unsafe { first.wrapping_offset(row * apart).read() };
                    }
                    // SAFETY: `line` holds as many elements as the register.
                    let line = unsafe { $load(line.as_ptr()) };
                    *total = $add(*total, $multiply(line, $splat(value)));
                }
            }
            let (sums, _) = sums.as_chunks_mut::<$lanes>();
            for (sums, total) in sums.iter_mut().zip(totals) {
                // SAFETY: `sums` holds as many elements as the register.
                unsafe { $store(sums.as_mut_ptr(), total) };
            }
        }
    };
}

kernel!(
    "avx512f",
    double_512,
    f64,
    8,
    4,
    turned_512,
    _mm512_loadu_pd,
    _mm512_storeu_pd,
    _mm512_set1_pd,
    _mm512_add_pd,
    _mm512_mul_pd
);
kernel!(
    "avx",
    double_256,
    f64,
    4,
    2,
    turned_256,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_mul_pd
);
kernel!(
    "avx",
    single_256,
    f32,
    8,
    4,
    turned_single,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_mul_ps
);

/// Defines the kernel `$name`, which adds rows of `$element` times their numbers to `$lanes`
/// sums at a time, and the part `$some` of it for `ROWS` rows, from the instructions that
/// load, store, fill, add and multiply one register. `$masked` loads the elements of one
/// whose numbers of `$integer` in another are negative.
macro_rules! down {
    (
        $name:ident, $some:ident, $element:ty, $lanes:literal, $integer:ty,
        $masked:ident, $fill_mask:ident, $load:ident, $store:ident, $splat:ident, $add:ident,
        $multiply:ident
    ) => {
        /// Adds each row times its element of `right` to `sums`, eight rows together, so that
        /// a sum is read and written once for eight products.
        ///
        /// # Safety
        ///
        /// As for [`Function`](super::Function).
        #[allow(unsafe_code, reason = "reads a matrix compiled code points to")]
        #[target_feature(enable = "avx")]
        unsafe fn $name(
            left: *const $element,
            apart: isize,
            right: &[$element],
            sums: &mut [$element],
        ) {
            let (registers, last) = sums.as_chunks_mut::<$lanes>();
            // The last sums, with zeros after them, and which of them they are.
            let (mut whole, mut kept) = ([0.0; $lanes], [0 as $integer; $lanes]);
            whole[..last.len()].copy_from_slice(last);
            kept[..last.len()].fill(-1);
            let mut sums = (registers, &mut whole, &kept);
            let (groups, others) = right.as_chunks::<TOGETHER>();
            for (group, values) in groups.iter().enumerate() {
                let row = (group * TOGETHER).cast_signed();
                // SAFETY: the caller's promise, for these eight rows.
                unsafe { $some(left.wrapping_offset(row * apart), apart, values, &mut sums) };
            }
            let mut row = groups.len() * TOGETHER;
            let (four, others) = others.as_chunks::<4>();
            for values in four {
                let first = left.wrapping_offset(row.cast_signed() * apart);
                // SAFETY: the caller's promise, for these four rows.
                unsafe { $some(first, apart, values, &mut sums) };
                row += 4;
            }
            for &value in others {
                let first = left.wrapping_offset(row.cast_signed() * apart);
                // SAFETY: the caller's promise, for this row.
                unsafe { $some(first, apart, &[value], &mut sums) };
                row += 1;
            }
            last.copy_from_slice(&whole[..last.len()]);
        }

        /// Adds `ROWS` rows times their `values` to the sums: those that fill registers, and
        /// the last ones in an array as long as one, with -1 in another where they are.
        ///
        /// # Safety
        ///
        /// As for [`Function`](super::Function).
        #[allow(unsafe_code, reason = "vector loads and stores go through pointers")]
        #[target_feature(enable = "avx")]
        #[inline]
        unsafe fn $some<const ROWS: usize>(
            left: *const $element,
            apart: isize,
            values: &[$element; ROWS],
            (registers, last, kept): &mut (
                &mut [[$element; $lanes]],
                &mut [$element; $lanes],
                &[$integer; $lanes],
            ),
        ) {
            let values = values.map(|value| $splat(value));
            let done = registers.len() * $lanes;
            for (place, sums) in registers.iter_mut().enumerate() {
                let first = left.wrapping_add(place * $lanes);
                // SAFETY: `sums` holds as many elements as the register.
                let mut total = unsafe { $load(sums.as_ptr()) };
                for (row, &value) in values.iter().enumerate() {
                    let at = first.wrapping_offset(row.cast_signed() * apart);
                    // SAFETY: the elements above these sums lie in the matrix.
                    let line = unsafe { $load(at) };
                    total = $add(total, $multiply(line, value));
                }
                // SAFETY: as for the load.
                unsafe { $store(sums.as_mut_ptr(), total) };
            }
            if kept[0] == 0 {
                return;
            }
            // SAFETY: `kept` holds as many numbers as the register.
            let kept = unsafe { $fill_mask(kept.as_ptr().cast()) };
            // SAFETY: `last` holds as many elements as the register.
            let mut total = unsafe { $load(last.as_ptr()) };
            for (row, &value) in values.iter().enumerate() {
                let at = left.wrapping_offset(row.cast_signed() * apart + done.cast_signed());
                // SAFETY: only the elements above these sums are read.
                let line = unsafe { $masked(at, kept) };
                total = $add(total, $multiply(line, value));
            }
            // SAFETY: as for the load.
            unsafe { $store(last.as_mut_ptr(), total) };
        }
    };
}

down!(
    down_double,
    some_double,
    f64,
    4,
    i64,
    _mm256_maskload_pd,
    _mm256_loadu_si256,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_mul_pd
);
down!(
    down_single,
    some_single,
    f32,
    8,
    i32,
    _mm256_maskload_ps,
    _mm256_loadu_si256,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_mul_ps
);

/// Four columns of eight rows, each column in a register: rows four apart are read into the
/// two halves of one, as a processor does without the unit that turns them.
///
/// # Safety
///
/// Those elements lie in the matrix, and nothing writes them meanwhile.
#[allow(unsafe_code, reason = "vector loads go through pointers")]
#[target_feature(enable = "avx512f")]
#[inline]
unsafe fn turned_512(at: *const f64, apart: isize) -> [__m512d; 4] {
    let mut pairs = [_mm512_set1_pd(0.0); 4];
    for (row, pair) in pairs.iter_mut().enumerate() {
        let row = row.cast_signed();
        // SAFETY: the caller promised four elements of this row.
        let low = unsafe { _mm256_loadu_pd(at.wrapping_offset(row * apart)) };
        // SAFETY: and of the one four rows below.
        let high = unsafe { _mm256_loadu_pd(at.wrapping_offset((row + 4) * apart)) };
        *pair = _mm512_insertf64x4::<1>(_mm512_castpd256_pd512(low), high);
    }
    let [a, b, c, d] = pairs;
    let (even, odd) = (_mm512_unpacklo_pd(a, b), _mm512_unpackhi_pd(a, b));
    let (even_below, odd_below) = (_mm512_unpacklo_pd(c, d), _mm512_unpackhi_pd(c, d));
    let front = _mm512_setr_epi64(0, 1, 8, 9, 4, 5, 12, 13);
    let back = _mm512_setr_epi64(2, 3, 10, 11, 6, 7, 14, 15);
    [
        _mm512_permutex2var_pd(even, front, even_below),
        _mm512_permutex2var_pd(odd, front, odd_below),
        _mm512_permutex2var_pd(even, back, even_below),
        _mm512_permutex2var_pd(odd, back, odd_below),
    ]
}

/// Two columns of four rows, as [`turned_512`] reads four of eight.
///
/// # Safety
///
/// As for [`turned_512`].
#[allow(unsafe_code, reason = "vector loads go through pointers")]
#[target_feature(enable = "avx")]
#[inline]
unsafe fn turned_256(at: *const f64, apart: isize) -> [__m256d; 2] {
    let mut pairs = [_mm256_set1_pd(0.0); 2];
    for (row, pair) in pairs.iter_mut().enumerate() {
        let row = row.cast_signed();
        // SAFETY: the caller promised two elements of this row.
        let low = unsafe { _mm_loadu_pd(at.wrapping_offset(row * apart)) };
        // SAFETY: and of the one two rows below.
        let high = unsafe { _mm_loadu_pd(at.wrapping_offset((row + 2) * apart)) };
        *pair = _mm256_insertf128_pd::<1>(_mm256_castpd128_pd256(low), high);
    }
    let [a, b] = pairs;
    [_mm256_unpacklo_pd(a, b), _mm256_unpackhi_pd(a, b)]
}

/// Four columns of eight rows of `f32`, as [`turned_512`] reads those of `f64`.
///
/// # Safety
///
/// As for [`turned_512`].
#[allow(unsafe_code, reason = "vector loads go through pointers")]
#[target_feature(enable = "avx")]
#[inline]
unsafe fn turned_single(at: *const f32, apart: isize) -> [__m256; 4] {
    let mut pairs = [_mm256_set1_ps(0.0); 4];
    for (row, pair) in pairs.iter_mut().enumerate() {
        let row = row.cast_signed();
        // SAFETY: the caller promised four elements of this row.
        let low = unsafe { _mm_loadu_ps(at.wrapping_offset(row * apart)) };
        // SAFETY: and of the one four rows below.
        let high = unsafe { _mm_loadu_ps(at.wrapping_offset((row + 4) * apart)) };
        *pair = _mm256_insertf128_ps::<1>(_mm256_castps128_ps256(low), high);
    }
    let [a, b, c, d] = pairs;
    let (front, back) = (_mm256_unpacklo_ps(a, b), _mm256_unpackhi_ps(a, b));
    let (front_below, back_below) = (_mm256_unpacklo_ps(c, d), _mm256_unpackhi_ps(c, d));
    [
        _mm256_shuffle_ps::<0b0100_0100>(front, front_below),
        _mm256_shuffle_ps::<0b1110_1110>(front, front_below),
        _mm256_shuffle_ps::<0b0100_0100>(back, back_below),
        _mm256_shuffle_ps::<0b1110_1110>(back, back_below),
    ]
}
