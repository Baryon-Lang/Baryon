//! The fast steps on arm64, two lanes to a register.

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
use std::arch::aarch64::{
    uint64x2_t, vabsq_f64, vaddq_f64, vaddq_u64, vandq_u64, vbslq_f64, vceqq_f64, vcltq_f64,
    vcombine_f64, vdivq_f64, vdup_n_f64, vdupq_n_f64, vdupq_n_u64, vfmaq_f64, vfmsq_f64,
    vgetq_lane_f64, vgetq_lane_s64, vgetq_lane_u64, vmulq_f64, vnegq_f64, vorrq_u64,
    vreinterpretq_f64_u64, vreinterpretq_s64_f64, vreinterpretq_u64_f64, vshlq_n_u64, vshrq_n_u64,
    vsqrtq_f64, vsubq_f64, vzip1q_f64, vzip2q_f64,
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

/// `a / b`.
#[inline]
#[target_feature(enable = "neon")]
fn divide(a: Two, b: Two) -> Two {
    vdivq_f64(a, b)
}

/// The square root of `a`.
#[inline]
#[target_feature(enable = "neon")]
fn square_root(a: Two) -> Two {
    vsqrtq_f64(a)
}

/// `a` in the lanes where the comparison `which` holds, `b` in the others.
#[inline]
#[target_feature(enable = "neon")]
fn choose(which: uint64x2_t, a: Two, b: Two) -> Two {
    vbslq_f64(which, a, b)
}

/// `a` with the sign of `b`.
#[inline]
#[target_feature(enable = "neon")]
fn with_sign(a: Two, b: Two) -> Two {
    vbslq_f64(vdupq_n_u64(1 << 63), b, a)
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

/// Each lane, a normal float above zero, split as `logarithm::split_bits` does: its exponent, its
/// entry in the tables of logarithms in the last bits, and its mantissa.
#[inline]
#[target_feature(enable = "neon")]
fn split(x: Two) -> (Two, Two, Two) {
    let bits = vreinterpretq_u64_f64(x);
    let entry = vshrq_n_u64::<45>(bits);
    let exponent = vshrq_n_u64::<52>(vaddq_u64(bits, vdupq_n_u64(1 << 45)));
    let units = vreinterpretq_u64_f64(splat(power_of_two(52)));
    let exponent = vreinterpretq_f64_u64(vorrq_u64(units, exponent));
    let exponent = subtract(exponent, splat(power_of_two(52) + 1023.0));
    let fraction = vandq_u64(bits, vdupq_n_u64((1 << 52) - 1));
    let mantissa = vorrq_u64(fraction, vreinterpretq_u64_f64(splat(1.0)));
    (
        exponent,
        vreinterpretq_f64_u64(entry),
        vreinterpretq_f64_u64(mantissa),
    )
}

/// The reciprocal of the entry in the last 7 bits of each lane, and its logarithm in `table`.
#[inline]
#[target_feature(enable = "neon")]
fn look_up_logarithm(table: &[Pair; 128], entry: Two) -> (Two, Pairs) {
    let entries = vreinterpretq_s64_f64(entry);
    let reciprocal = |entry: i64| RECIPROCALS[usize::from(entry.to_le_bytes()[0] & 127)];
    let reciprocals = vcombine_f64(
        vdup_n_f64(reciprocal(vgetq_lane_s64::<0>(entries))),
        vdup_n_f64(reciprocal(vgetq_lane_s64::<1>(entries))),
    );
    (reciprocals, look_up(table, entry, 0))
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

point_steps!(Two, 2, [0, 1, 2, 3], "neon");
logarithm_steps!(Two, "neon");

arcsine_steps!(Two, 2, "neon");

whole_steps!(Two, "neon");
