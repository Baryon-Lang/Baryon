//! The sort with AVX-512's foundation, eight lanes to a register.

use super::steps::sort_steps;
use super::{ROWS, STRIDE};
use std::arch::x86_64::{
    __m512d, _CMP_LE_OQ, _CMP_LT_OQ, _mm_cvtsi64_si128, _mm512_cmp_pd_mask, _mm512_cvtepu8_epi64,
    _mm512_loadu_pd, _mm512_mask_blend_pd, _mm512_max_pd, _mm512_min_pd, _mm512_permute_pd,
    _mm512_permutex_pd, _mm512_permutexvar_pd, _mm512_set1_pd, _mm512_shuffle_f64x2,
    _mm512_storeu_pd,
};

/// For each set of lanes, bit `i` for lane `i`, those lanes followed by the others, one in each
/// byte from the lowest up.
static PACKED: [i64; 256] = {
    let mut table = [0; 256];
    let mut set = 0;
    while set < 256 {
        let mut place = 0;
        let mut turn = 0;
        while turn < 16 {
            // The lanes in the set are looked at first, then all of them again for the others.
            let lane = turn % 8;
            if (set >> lane & 1 == 1) == (turn < 8) {
                table[set] |= lane << (8 * place);
                place += 1;
            }
            turn += 1;
        }
        set += 1;
    }
    table
};

/// `value` in every lane.
#[inline]
#[target_feature(enable = "avx512f")]
fn splat(value: f64) -> __m512d {
    _mm512_set1_pd(value)
}

/// The numbers of `values` from `at` on.
#[inline]
#[target_feature(enable = "avx512f")]
#[allow(unsafe_code, reason = "a load from memory takes an address")]
fn load(values: &[f64], at: usize) -> __m512d {
    let from = &values[at..at + LANES];
    // SAFETY: `from` holds the eight floats that are read, at any alignment.
    unsafe { _mm512_loadu_pd(from.as_ptr()) }
}

/// Writes the lanes of `row` to `values` from `at` on.
#[inline]
#[target_feature(enable = "avx512f")]
#[allow(unsafe_code, reason = "a store to memory takes an address")]
fn store(values: &mut [f64], at: usize, row: __m512d) {
    let to = &mut values[at..at + LANES];
    // SAFETY: `to` holds the eight floats that are written, at any alignment.
    unsafe { _mm512_storeu_pd(to.as_mut_ptr(), row) }
}

/// The smaller number of each lane.
#[inline]
#[target_feature(enable = "avx512f")]
fn least(a: __m512d, b: __m512d) -> __m512d {
    _mm512_min_pd(a, b)
}

/// The larger number of each lane.
#[inline]
#[target_feature(enable = "avx512f")]
fn greatest(a: __m512d, b: __m512d) -> __m512d {
    _mm512_max_pd(a, b)
}

/// The numbers of `row` below `pivots`, or with `EQUAL` up to them, followed by the others, and how
/// many the first are.
#[inline]
#[target_feature(enable = "avx512f")]
fn dealt<const EQUAL: bool>(row: __m512d, pivots: __m512d) -> (__m512d, usize) {
    let set = if EQUAL {
        _mm512_cmp_pd_mask::<_CMP_LE_OQ>(row, pivots)
    } else {
        _mm512_cmp_pd_mask::<_CMP_LT_OQ>(row, pivots)
    };
    let order = _mm512_cvtepu8_epi64(_mm_cvtsi64_si128(PACKED[usize::from(set)]));
    (_mm512_permutexvar_pd(order, row), set.count_ones() as usize)
}

/// Each pair of lanes the other way round.
#[inline]
#[target_feature(enable = "avx512f")]
fn turned_pairs(row: __m512d) -> __m512d {
    _mm512_permute_pd::<0b0101_0101>(row)
}

/// Each four lanes the other way round.
#[inline]
#[target_feature(enable = "avx512f")]
fn turned_fours(row: __m512d) -> __m512d {
    _mm512_permutex_pd::<0b00_01_10_11>(row)
}

/// All lanes the other way round.
#[inline]
#[target_feature(enable = "avx512f")]
fn turned_eights(row: __m512d) -> __m512d {
    let row = turned_fours(row);
    _mm512_shuffle_f64x2::<0b01_00_11_10>(row, row)
}

/// `row` with each lane of a pair in order.
#[inline]
#[target_feature(enable = "avx512f")]
fn ordered_pairs(row: __m512d) -> __m512d {
    let other = turned_pairs(row);
    _mm512_mask_blend_pd(0b1010_1010, least(row, other), greatest(row, other))
}

/// `row` with the outer two and the inner two of each four lanes in order.
#[inline]
#[target_feature(enable = "avx512f")]
fn ordered_fours(row: __m512d) -> __m512d {
    let other = turned_fours(row);
    _mm512_mask_blend_pd(0b1100_1100, least(row, other), greatest(row, other))
}

/// `row` with lanes 0 and 2, and 1 and 3, of each four in order.
#[inline]
#[target_feature(enable = "avx512f")]
fn ordered_halves(row: __m512d) -> __m512d {
    let other = _mm512_permutex_pd::<0b01_00_11_10>(row);
    _mm512_mask_blend_pd(0b1100_1100, least(row, other), greatest(row, other))
}

/// `row` with lanes 0 and 7, 1 and 6, 2 and 5, and 3 and 4 in order.
#[inline]
#[target_feature(enable = "avx512f")]
fn ordered_eights(row: __m512d) -> __m512d {
    let other = turned_eights(row);
    _mm512_mask_blend_pd(0b1111_0000, least(row, other), greatest(row, other))
}

sort_steps!(__m512d, 8, "avx512f",
    turned_pairs => ordered_pairs;
    turned_fours => ordered_fours, ordered_pairs;
    turned_eights => ordered_eights, ordered_halves, ordered_pairs);
