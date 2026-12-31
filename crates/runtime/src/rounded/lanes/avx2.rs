//! The fast steps with AVX2 and fused multiply-add, four lanes to a register.

use super::arcsine_steps::arcsine_steps;
use super::logarithm_steps::logarithm_steps;
use super::point_steps::point_steps;
use super::steps::fast_steps;
use super::whole_steps::whole_steps;
use super::{ARCSINES, ARCTANGENTS, Arguments, LANES, NORMAL, SHIFT, Two, finish, finish_two};
use crate::rounded::arithmetic::power_of_two;
use crate::rounded::exponential::ERROR;
use crate::rounded::exponential_tables::POWERS;
use crate::rounded::logarithm::{BINARY, DECIMAL, STEP};
use crate::rounded::logarithm_tables::{LOGARITHMS, RECIPROCALS};
use crate::rounded::logarithm2_tables::LOGARITHMS2;
use crate::rounded::pair::Pair;
use crate::rounded::rest::{ERROR_LEAST, ERROR_PER_SQUARE};
use crate::rounded::sine_tables::SINES;
use crate::rounded::whole_power;
use std::arch::x86_64::{
    __m256d, _CMP_EQ_OQ, _CMP_LT_OQ, _mm_cvtsi128_si64, _mm_extract_epi64, _mm_set_pd,
    _mm256_add_epi64, _mm256_add_pd, _mm256_and_pd, _mm256_andnot_pd, _mm256_blendv_pd,
    _mm256_castpd_si256, _mm256_castsi256_pd, _mm256_castsi256_si128, _mm256_cmp_pd, _mm256_div_pd,
    _mm256_extracti128_si256, _mm256_fmadd_pd, _mm256_fmsub_pd, _mm256_fnmadd_pd,
    _mm256_movemask_pd, _mm256_mul_pd, _mm256_or_pd, _mm256_permute2f128_pd, _mm256_set_m128d,
    _mm256_set1_epi64x, _mm256_set1_pd, _mm256_slli_epi64, _mm256_sqrt_pd, _mm256_srli_epi64,
    _mm256_storeu_pd, _mm256_sub_pd, _mm256_unpackhi_pd, _mm256_unpacklo_pd, _mm256_xor_pd,
};

/// `value` in every lane.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn splat(value: f64) -> __m256d {
    _mm256_set1_pd(value)
}

/// `a + b`.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn add(a: __m256d, b: __m256d) -> __m256d {
    _mm256_add_pd(a, b)
}

/// `a - b`.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn subtract(a: __m256d, b: __m256d) -> __m256d {
    _mm256_sub_pd(a, b)
}

/// `a * b`.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn multiply(a: __m256d, b: __m256d) -> __m256d {
    _mm256_mul_pd(a, b)
}

/// `a / b`.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn divide(a: __m256d, b: __m256d) -> __m256d {
    _mm256_div_pd(a, b)
}

/// The square root of `a`.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn square_root(a: __m256d) -> __m256d {
    _mm256_sqrt_pd(a)
}

/// `a` in the lanes where the comparison `which` holds, `b` in the others.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn choose(which: __m256d, a: __m256d, b: __m256d) -> __m256d {
    _mm256_blendv_pd(b, a, which)
}

/// `a` with the sign of `b`.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn with_sign(a: __m256d, b: __m256d) -> __m256d {
    let sign = _mm256_set1_pd(-0.0);
    _mm256_or_pd(_mm256_andnot_pd(sign, a), _mm256_and_pd(sign, b))
}

/// `a * b + c`, rounded once.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn multiply_add(a: __m256d, b: __m256d, c: __m256d) -> __m256d {
    _mm256_fmadd_pd(a, b, c)
}

/// `a * b - c`, rounded once.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn multiply_subtract(a: __m256d, b: __m256d, c: __m256d) -> __m256d {
    _mm256_fmsub_pd(a, b, c)
}

/// `c - a * b`, rounded once.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn negative_multiply_add(a: __m256d, b: __m256d, c: __m256d) -> __m256d {
    _mm256_fnmadd_pd(a, b, c)
}

/// `-a`.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn negate(a: __m256d) -> __m256d {
    _mm256_xor_pd(_mm256_set1_pd(-0.0), a)
}

/// Each lane without its sign.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn size(a: __m256d) -> __m256d {
    _mm256_andnot_pd(_mm256_set1_pd(-0.0), a)
}

/// The lanes where `a == b`, false for a NaN.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn equal(a: __m256d, b: __m256d) -> __m256d {
    _mm256_cmp_pd::<_CMP_EQ_OQ>(a, b)
}

/// The lanes where `a < b`, false for a NaN.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn less(a: __m256d, b: __m256d) -> __m256d {
    _mm256_cmp_pd::<_CMP_LT_OQ>(a, b)
}

/// Bit `i` set where all three comparisons hold in lane `i`.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn all_of(a: __m256d, b: __m256d, c: __m256d) -> u32 {
    _mm256_movemask_pd(_mm256_and_pd(_mm256_and_pd(a, b), c)).cast_unsigned()
}

/// The table's entry for the whole number each lane of `steps` holds in its last bits, plus
/// `offset`, modulo the table's length, a power of two up to 256.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn look_up<const LENGTH: usize>(table: &[Pair; LENGTH], steps: __m256d, offset: i64) -> Pairs {
    let steps = _mm256_castpd_si256(steps);
    let low = _mm256_castsi256_si128(steps);
    let high = _mm256_extracti128_si256::<1>(steps);
    let entry = |step: i64| {
        let entry = table[usize::from((step + offset).to_le_bytes()[0]) & (LENGTH - 1)];
        _mm_set_pd(entry.low, entry.high)
    };
    let first = entry(_mm_cvtsi128_si64(low));
    let second = entry(_mm_extract_epi64::<1>(low));
    let third = entry(_mm_cvtsi128_si64(high));
    let fourth = entry(_mm_extract_epi64::<1>(high));
    let odd = _mm256_set_m128d(third, first);
    let even = _mm256_set_m128d(fourth, second);
    (_mm256_unpacklo_pd(odd, even), _mm256_unpackhi_pd(odd, even))
}

/// `a` times 2 to the power `steps / 128`, rounded down, where each lane of `steps` holds a
/// whole number in its last bits and the result is a normal float.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn scale(a: __m256d, steps: __m256d) -> __m256d {
    let power = _mm256_srli_epi64::<7>(_mm256_castpd_si256(steps));
    let bits = _mm256_add_epi64(_mm256_castpd_si256(a), _mm256_slli_epi64::<52>(power));
    _mm256_castsi256_pd(bits)
}

/// Each lane, a normal float above zero, split as `logarithm::split_bits` does: its exponent, its
/// entry in the tables of logarithms in the last bits, and its mantissa.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn split(x: __m256d) -> (__m256d, __m256d, __m256d) {
    let bits = _mm256_castpd_si256(x);
    let entry = _mm256_srli_epi64::<45>(bits);
    let exponent = _mm256_srli_epi64::<52>(_mm256_add_epi64(bits, _mm256_set1_epi64x(1 << 45)));
    let units = splat(power_of_two(52));
    let exponent = _mm256_or_pd(units, _mm256_castsi256_pd(exponent));
    let exponent = subtract(exponent, splat(power_of_two(52) + 1023.0));
    let field = splat(f64::INFINITY);
    let mantissa = _mm256_or_pd(_mm256_andnot_pd(field, x), splat(1.0));
    (exponent, _mm256_castsi256_pd(entry), mantissa)
}

/// The reciprocal of the entry in the last 7 bits of each lane, and its logarithm in `table`.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn look_up_logarithm(table: &[Pair; 128], entry: __m256d) -> (__m256d, Pairs) {
    let entries = _mm256_castpd_si256(entry);
    let low = _mm256_castsi256_si128(entries);
    let high = _mm256_extracti128_si256::<1>(entries);
    let reciprocal = |entry: i64| RECIPROCALS[usize::from(entry.to_le_bytes()[0] & 127)];
    let first = _mm_set_pd(
        reciprocal(_mm_extract_epi64::<1>(low)),
        reciprocal(_mm_cvtsi128_si64(low)),
    );
    let second = _mm_set_pd(
        reciprocal(_mm_extract_epi64::<1>(high)),
        reciprocal(_mm_cvtsi128_si64(high)),
    );
    let reciprocals = _mm256_set_m128d(second, first);
    (reciprocals, look_up(table, entry, 0))
}

/// The eight arguments in two registers.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn gather([first, second, third, fourth]: Arguments) -> [__m256d; 2] {
    [
        _mm256_set_m128d(second, first),
        _mm256_set_m128d(fourth, third),
    ]
}

/// The lanes as an array.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn floats(a: __m256d) -> [f64; 4] {
    let mut floats = [0.0; 4];
    #[allow(unsafe_code, reason = "a register is stored through a pointer")]
    // SAFETY: the pointer is to four floats, and the store asks for no alignment.
    unsafe {
        _mm256_storeu_pd(floats.as_mut_ptr(), a);
    }
    floats
}

/// The lanes of `first` and `second` side by side: the first of each, the second of each and so on.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn pairs(first: __m256d, second: __m256d) -> [[f64; 2]; 4] {
    let odd = _mm256_unpacklo_pd(first, second);
    let even = _mm256_unpackhi_pd(first, second);
    let low = floats(_mm256_permute2f128_pd::<0x20>(odd, even));
    let high = floats(_mm256_permute2f128_pd::<0x31>(odd, even));
    [
        [low[0], low[1]],
        [low[2], low[3]],
        [high[0], high[1]],
        [high[2], high[3]],
    ]
}

fast_steps!(__m256d, 4, [0, 1], "avx2,fma");

point_steps!(__m256d, 4, [0, 1], "avx2,fma");
logarithm_steps!(__m256d, "avx2,fma");

arcsine_steps!(__m256d, 4, "avx2,fma");

whole_steps!(__m256d, "avx2,fma");
