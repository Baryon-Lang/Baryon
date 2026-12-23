//! The fast steps on arm64, two lanes to a register.

use super::steps::fast_steps;
use super::{Arguments, LANES, SHIFT, Two, finish};
use crate::rounded::arithmetic::power_of_two;
use crate::rounded::exponential::ERROR;
use crate::rounded::exponential_tables::POWERS;
use crate::rounded::pair::Pair;
use crate::rounded::rest::{ERROR_LEAST, ERROR_PER_SQUARE};
use crate::rounded::sine_tables::SINES;
use std::arch::aarch64::{
    uint64x2_t, vabsq_f64, vaddq_f64, vaddq_u64, vandq_u64, vceqq_f64, vcltq_f64, vcombine_f64,
    vdup_n_f64, vdupq_n_f64, vfmaq_f64, vfmsq_f64, vgetq_lane_f64, vgetq_lane_s64, vgetq_lane_u64,
    vmulq_f64, vnegq_f64, vreinterpretq_f64_u64, vreinterpretq_s64_f64, vreinterpretq_u64_f64,
    vshlq_n_u64, vshrq_n_u64, vsubq_f64, vzip1q_f64, vzip2q_f64,
};

/// `value` in every lane.
#[inline]
#[target_feature(enable = "neon")]
fn splat(value: f64) -> Two {
    vdupq_n_f64(value)
}

/// `a + b`.
#[inline]
#[target_feature(enable = "neon")]
fn add(a: Two, b: Two) -> Two {
    vaddq_f64(a, b)
}

/// `a - b`.
#[inline]
#[target_feature(enable = "neon")]
fn subtract(a: Two, b: Two) -> Two {
    vsubq_f64(a, b)
}

/// `a * b`.
#[inline]
#[target_feature(enable = "neon")]
fn multiply(a: Two, b: Two) -> Two {
    vmulq_f64(a, b)
}

/// `a * b + c`, rounded once.
#[inline]
#[target_feature(enable = "neon")]
fn multiply_add(a: Two, b: Two, c: Two) -> Two {
    vfmaq_f64(c, a, b)
}

/// `a * b - c`, rounded once.
#[inline]
#[target_feature(enable = "neon")]
fn multiply_subtract(a: Two, b: Two, c: Two) -> Two {
    vnegq_f64(vfmsq_f64(c, a, b))
}

/// `c - a * b`, rounded once.
#[inline]
#[target_feature(enable = "neon")]
fn negative_multiply_add(a: Two, b: Two, c: Two) -> Two {
    vfmsq_f64(c, a, b)
}

/// `-a`.
#[inline]
#[target_feature(enable = "neon")]
fn negate(a: Two) -> Two {
    vnegq_f64(a)
}

/// Each lane without its sign.
#[inline]
#[target_feature(enable = "neon")]
fn size(a: Two) -> Two {
    vabsq_f64(a)
}

/// The lanes where `a == b`, false for a NaN.
#[inline]
#[target_feature(enable = "neon")]
fn equal(a: Two, b: Two) -> uint64x2_t {
    vceqq_f64(a, b)
}

/// The lanes where `a < b`, false for a NaN.
#[inline]
#[target_feature(enable = "neon")]
fn less(a: Two, b: Two) -> uint64x2_t {
    vcltq_f64(a, b)
}

/// Bit `i` set where all three comparisons hold in lane `i`.
#[inline]
#[target_feature(enable = "neon")]
fn all_of(a: uint64x2_t, b: uint64x2_t, c: uint64x2_t) -> u32 {
    let all = vandq_u64(vandq_u64(a, b), c);
    u32::from(vgetq_lane_u64::<0>(all) != 0) | u32::from(vgetq_lane_u64::<1>(all) != 0) << 1
}

/// The table's entry for the whole number each lane of `steps` holds in its last bits, plus
/// `offset`, modulo the table's length, a power of two up to 256.
#[inline]
#[target_feature(enable = "neon")]
fn look_up<const LENGTH: usize>(table: &[Pair; LENGTH], steps: Two, offset: i64) -> Pairs {
    let steps = vreinterpretq_s64_f64(steps);
    let entry = |step: i64| {
        let entry = table[usize::from((step + offset).to_le_bytes()[0]) & (LENGTH - 1)];
        vcombine_f64(vdup_n_f64(entry.high), vdup_n_f64(entry.low))
    };
    let first = entry(vgetq_lane_s64::<0>(steps));
    let second = entry(vgetq_lane_s64::<1>(steps));
    (vzip1q_f64(first, second), vzip2q_f64(first, second))
}

/// `a` times 2 to the power `steps / 128`, rounded down, where each lane of `steps` holds a
/// whole number in its last bits and the result is a normal float.
#[inline]
#[target_feature(enable = "neon")]
fn scale(a: Two, steps: Two) -> Two {
    let power = vshrq_n_u64::<7>(vreinterpretq_u64_f64(steps));
    vreinterpretq_f64_u64(vaddq_u64(
        vreinterpretq_u64_f64(a),
        vshlq_n_u64::<52>(power),
    ))
}

/// The eight arguments in four registers, as they arrive.
#[inline]
#[target_feature(enable = "neon")]
fn gather(arguments: Arguments) -> [Two; 4] {
    arguments
}

/// The lanes as an array.
#[inline]
#[target_feature(enable = "neon")]
fn floats(a: Two) -> [f64; 2] {
    [vgetq_lane_f64::<0>(a), vgetq_lane_f64::<1>(a)]
}

/// The lanes of `a` and `b` side by side: the first of each, then the second of each.
#[inline]
#[target_feature(enable = "neon")]
fn pairs(a: Two, b: Two) -> [[f64; 2]; 2] {
    [floats(vzip1q_f64(a, b)), floats(vzip2q_f64(a, b))]
}

fast_steps!(Two, 2, [0, 1, 2, 3], "neon");
