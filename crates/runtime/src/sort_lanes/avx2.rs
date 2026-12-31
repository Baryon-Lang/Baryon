//! The sort with AVX2, four lanes to a register.

use super::steps::sort_steps;
use super::{ROWS, STRIDE};
use std::arch::x86_64::{
    __m256d, _CMP_LE_OQ, _CMP_LT_OQ, _mm256_blend_pd, _mm256_castpd_si256, _mm256_castsi256_pd,
    _mm256_cmp_pd, _mm256_loadu_pd, _mm256_loadu_si256, _mm256_max_pd, _mm256_min_pd,
    _mm256_movemask_pd, _mm256_permute_pd, _mm256_permute4x64_pd, _mm256_permutevar8x32_epi32,
    _mm256_set1_pd, _mm256_storeu_pd,
};

/// For each set of lanes, bit `i` for lane `i`, those lanes followed by the others, each named by
/// its two halves of 32 bits.
static PACKED: [[u32; 8]; 16] = {
    let mut table = [[0; 8]; 16];
    let mut set = 0;
    while set < 16 {
        let mut place = 0;
        let mut turn = 0;
        while turn < 8 {
            // The lanes in the set are looked at first, then all of them again for the others.
            let lane = turn % 4;
            if (set >> lane & 1 == 1) == (turn < 4) {
                table[set][place] = 2 * lane;
                table[set][place + 1] = 2 * lane + 1;
                place += 2;
            }
            turn += 1;
        }
        set += 1;
    }
    table
};

/// `value` in every lane.
#[inline]
#[target_feature(enable = "avx2")]
fn splat(value: f64) -> __m256d {
    _mm256_set1_pd(value)
}

/// The numbers of `values` from `at` on.
#[inline]
#[target_feature(enable = "avx2")]
#[allow(unsafe_code, reason = "a load from memory takes an address")]
fn load(values: &[f64], at: usize) -> __m256d {
    let from = &values[at..at + LANES];
    // SAFETY: `from` holds the four floats that are read, at any alignment.
    unsafe { _mm256_loadu_pd(from.as_ptr()) }
}

/// Writes the lanes of `row` to `values` from `at` on.
#[inline]
#[target_feature(enable = "avx2")]
#[allow(unsafe_code, reason = "a store to memory takes an address")]
fn store(values: &mut [f64], at: usize, row: __m256d) {
    let to = &mut values[at..at + LANES];
    // SAFETY: `to` holds the four floats that are written, at any alignment.
    unsafe { _mm256_storeu_pd(to.as_mut_ptr(), row) }
}

/// The smaller number of each lane.
#[inline]
#[target_feature(enable = "avx2")]
fn least(a: __m256d, b: __m256d) -> __m256d {
    _mm256_min_pd(a, b)
}

/// The larger number of each lane.
#[inline]
#[target_feature(enable = "avx2")]
fn greatest(a: __m256d, b: __m256d) -> __m256d {
    _mm256_max_pd(a, b)
}

/// The numbers of `row` below `pivots`, or with `EQUAL` up to them, followed by the others, and how
/// many the first are.
#[inline]
#[target_feature(enable = "avx2")]
#[allow(unsafe_code, reason = "a load from memory takes an address")]
fn dealt<const EQUAL: bool>(row: __m256d, pivots: __m256d) -> (__m256d, usize) {
    let below = if EQUAL {
        _mm256_cmp_pd::<_CMP_LE_OQ>(row, pivots)
    } else {
        _mm256_cmp_pd::<_CMP_LT_OQ>(row, pivots)
    };
    let set = _mm256_movemask_pd(below).cast_unsigned();
    let order = &PACKED[set as usize & 15];
    // SAFETY: `order` holds the 32 bytes that are read, at any alignment.
    let order = unsafe { _mm256_loadu_si256(order.as_ptr().cast()) };
    let packed = _mm256_permutevar8x32_epi32(_mm256_castpd_si256(row), order);
    (_mm256_castsi256_pd(packed), set.count_ones() as usize)
}

/// Lanes 1, 0, 3 and 2.
#[inline]
#[target_feature(enable = "avx2")]
fn turned_pairs(row: __m256d) -> __m256d {
    _mm256_permute_pd::<0b0101>(row)
}

/// Lanes 3, 2, 1 and 0.
#[inline]
#[target_feature(enable = "avx2")]
fn turned_fours(row: __m256d) -> __m256d {
    _mm256_permute4x64_pd::<0b00_01_10_11>(row)
}

/// `row` with each lane of a pair in order.
#[inline]
#[target_feature(enable = "avx2")]
fn ordered_pairs(row: __m256d) -> __m256d {
    let other = turned_pairs(row);
    _mm256_blend_pd::<0b1010>(least(row, other), greatest(row, other))
}

/// `row` with lanes 0 and 3, and 1 and 2, in order.
#[inline]
#[target_feature(enable = "avx2")]
fn ordered_fours(row: __m256d) -> __m256d {
    let other = turned_fours(row);
    _mm256_blend_pd::<0b1100>(least(row, other), greatest(row, other))
}

sort_steps!(__m256d, 4, "avx2",
    turned_pairs => ordered_pairs;
    turned_fours => ordered_fours, ordered_pairs);

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether [`sort_columns`] sorts every column of zeros and ones, four at a time.
    #[target_feature(enable = "avx2")]
    fn sorts_zeros_and_ones() -> bool {
        (0..1_u32 << ROWS).step_by(LANES).all(|first| {
            let mut rows = [splat(0.0); ROWS];
            for (at, row) in rows.iter_mut().enumerate() {
                let bits = [0, 1, 2, 3].map(|lane| f64::from((first + lane) >> at & 1));
                *row = load(&bits, 0);
            }
            sort_columns(&mut rows);
            let mut above = [0.0; LANES];
            rows.iter().all(|&row| {
                let mut numbers = [0.0; LANES];
                store(&mut numbers, 0, row);
                let rises = numbers
                    .iter()
                    .zip(above)
                    .all(|(&here, above)| above <= here);
                above = numbers;
                rises
            })
        })
    }

    #[test]
    fn the_network_sorts_every_column() {
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: the processor has AVX2, all the function needs.
            #[allow(unsafe_code, reason = "calls code for a feature it checked for")]
            let sorts = unsafe { sorts_zeros_and_ones() };
            assert!(sorts);
        }
    }
}
