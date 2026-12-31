//! Correctly rounded mathematical functions (roadmap 1.13.25).
//!
//! The exact value of `sin(x)` almost never fits a float, so every library rounds. The functions
//! here give the float nearest the exact value, always. There is only one such float, so a
//! program gets the same bits on Linux and macOS, on every processor and with every version of
//! the C library, whose own functions are off by one in the last place on up to a few inputs in
//! a hundred, as `docs/design/correctly-rounded-maths-study.md` measured.
//!
//! # How a function is computed
//!
//! Each works in two steps, as Ziv described:
//!
//! 1. **The fast step** computes the result as a pair of floats whose sum is right to about 65
//!    bits, with a bound on its error. When the sum less the bound and the sum plus the bound
//!    round to the same float, that float is the answer.
//! 2. **The accurate step** runs otherwise, for about one input in a thousand, and computes the
//!    result again to about 120 bits in integer arithmetic ([`wide`]), which decides every
//!    remaining input.
//!
//! A sine and a cosine have a shorter step before these two (the [`rest`] module), which decides
//! all but about one angle in a thousand.
//!
//! # Fused multiply-add
//!
//! A processor with fused multiply-add computes `a * b + c` with one rounding, which makes the
//! fast step up to twice as fast. Every arm64 processor has it, and nearly every x86-64 one since
//! 2013, but not all, so on x86-64 each call asks the processor's features, which the standard
//! library reads once and keeps. The fast step is written once over the
//! [`Arithmetic`](arithmetic::Arithmetic) trait and compiled both ways. The two ways differ in their last bits before the rounding and never after
//! it, and the tests check both.
//!
//! # `f32`
//!
//! The [`single`] module holds the functions for an `f32`, each a short step of its own and then
//! these.
//!
//! # Eight numbers at once
//!
//! The [`lanes`] module gives `exp`, `sin`, `cos`, the last two together and `pow` of eight
//! numbers, for loops: the same first steps over vector registers, and so the same bits.
//!
//! # Whole powers
//!
//! `x**3` and its like need no logarithm: the [`whole_power`] module multiplies.
//!
//! # Provenance
//!
//! The algorithms and tables are ported from LLVM libc (see `THIRD-PARTY-NOTICES.md`). It also
//! serves the other rounding modes and sets the C library's `errno`; a Baryon program has
//! neither, so what only served those is left out. [`hypotenuse`] and [`rest`] were written for
//! Baryon.

#![allow(
    clippy::inline_always,
    reason = "a fast step is compiled for fused multiply-add only where it is inlined"
)]
#![allow(
    clippy::float_cmp,
    reason = "the tests are for one exact float, or for two sums that rounded to the same one"
)]

mod arcsine;
mod arctangent;
mod arithmetic;
mod cube_root;
mod exponential;
mod exponential_tables;
mod hyperbolic;
mod hypotenuse;
mod inverse_tables;
pub(crate) mod lanes;
mod logarithm;
mod logarithm2_tables;
mod logarithm_tables;
mod pair;
mod power;
mod reduction;
mod reduction_tables;
mod rest;
mod sine_tables;
mod single;
mod tangent;
#[cfg(test)]
mod tests;
mod trigonometry;
mod whole_power;
mod wide;

use arithmetic::Fused;

/// Defines the function `$name`, which runs the generic function `$generic` with fused
/// multiply-add where the processor has it and without it elsewhere.
macro_rules! rounded_function {
    (
        $(#[$documentation:meta])*
        $name:ident($($argument:ident: $float:ty),+) -> $result:ty, $generic:path
    ) => {
        $(#[$documentation])*
        pub(crate) fn $name($($argument: $float),+) -> $result {
            /// The function compiled for processors with fused multiply-add.
            #[cfg(target_arch = "x86_64")]
            #[target_feature(enable = "fma")]
            fn fused($($argument: $float),+) -> $result {
                $generic(Fused, $($argument),+)
            }

            #[cfg(target_arch = "x86_64")]
            #[allow(unsafe_code, reason = "calls code for a processor feature it checked for")]
            if std::arch::is_x86_feature_detected!("fma") {
                // SAFETY: the processor has fused multiply-add, the only feature `fused` needs.
                unsafe { fused($($argument),+) }
            } else {
                $generic(arithmetic::Separate, $($argument),+)
            }
            #[cfg(not(target_arch = "x86_64"))]
            $generic(Fused, $($argument),+)
        }
    };
}

rounded_function! {
    /// The float nearest the sine of `x` radians; NaN for an infinity or NaN.
    sin(x: f64) -> f64, trigonometry::sin
}

rounded_function! {
    /// The float nearest the cosine of `x` radians; NaN for an infinity or NaN.
    cos(x: f64) -> f64, trigonometry::cos
}

rounded_function! {
    /// [`sin`] and [`cos`] of `x`, for less than the price of both.
    sin_and_cos(x: f64) -> (f64, f64), trigonometry::sine_and_cosine
}

rounded_function! {
    /// The float nearest the tangent of `x` radians; NaN for an infinity or NaN.
    tan(x: f64) -> f64, tangent::tan
}

rounded_function! {
    /// The float nearest the arcsine of `x` in radians; NaN past 1.0 in size.
    asin(x: f64) -> f64, arcsine::asin
}

rounded_function! {
    /// The float nearest the arccosine of `x` in radians; NaN past 1.0 in size.
    acos(x: f64) -> f64, arcsine::acos
}

rounded_function! {
    /// The float nearest the arctangent of `x` in radians.
    atan(x: f64) -> f64, arctangent::atan
}

rounded_function! {
    /// The float nearest the angle of the point `(x, y)` in radians, from -pi to pi, with C's rules
    /// for zeros and infinities.
    atan2(y: f64, x: f64) -> f64, arctangent::atan2
}

rounded_function! {
    /// The float nearest e to the power `x`: infinity past the largest float, 0.0 below half the
    /// smallest.
    exp(x: f64) -> f64, exponential::exp
}

rounded_function! {
    /// The float nearest the natural logarithm of `x`; minus infinity at zero and NaN below it.
    log(x: f64) -> f64, logarithm::log
}

rounded_function! {
    /// The float nearest the binary logarithm of `x`; minus infinity at zero and NaN below it.
    log2(x: f64) -> f64, logarithm::log2
}

rounded_function! {
    /// The float nearest the decimal logarithm of `x`; minus infinity at zero and NaN below it.
    log10(x: f64) -> f64, logarithm::log10
}

rounded_function! {
    /// The float nearest the hyperbolic sine of `x`; an infinity past the largest float.
    sinh(x: f64) -> f64, hyperbolic::sinh
}

rounded_function! {
    /// The float nearest the hyperbolic cosine of `x`; infinity past the largest float.
    cosh(x: f64) -> f64, hyperbolic::cosh
}

rounded_function! {
    /// The float nearest the hyperbolic tangent of `x`.
    tanh(x: f64) -> f64, hyperbolic::tanh
}

rounded_function! {
    /// The float nearest the cube root of `x`.
    cbrt(x: f64) -> f64, cube_root::cbrt
}

rounded_function! {
    /// The float nearest `x` to the power `y`, with C's rules for zeros, infinities and NaN.
    pow(x: f64, y: f64) -> f64, power::pow
}

rounded_function! {
    /// The float nearest the square root of `x * x + y * y`, which neither overflows nor vanishes on
    /// the way: infinity when either is infinite, even beside a NaN.
    hypot(x: f64, y: f64) -> f64, hypotenuse::hypot
}

rounded_function! {
    /// [`sin`] for an `f32`: the nearest `f32`.
    sin_f32(x: f32) -> f32, single::sin
}

rounded_function! {
    /// [`cos`] for an `f32`: the nearest `f32`.
    cos_f32(x: f32) -> f32, single::cos
}

rounded_function! {
    /// [`tan`] for an `f32`: the nearest `f32`.
    tan_f32(x: f32) -> f32, single::tan
}

rounded_function! {
    /// [`asin`] for an `f32`: the nearest `f32`.
    asin_f32(x: f32) -> f32, single::asin
}

rounded_function! {
    /// [`acos`] for an `f32`: the nearest `f32`.
    acos_f32(x: f32) -> f32, single::acos
}

rounded_function! {
    /// [`atan`] for an `f32`: the nearest `f32`.
    atan_f32(x: f32) -> f32, single::atan
}

rounded_function! {
    /// [`atan2`] for an `f32`: the nearest `f32`.
    atan2_f32(y: f32, x: f32) -> f32, single::atan2
}

rounded_function! {
    /// [`exp`] for an `f32`: the nearest `f32`.
    exp_f32(x: f32) -> f32, single::exp
}

rounded_function! {
    /// [`log`] for an `f32`: the nearest `f32`.
    log_f32(x: f32) -> f32, single::log
}

rounded_function! {
    /// [`log2`] for an `f32`: the nearest `f32`.
    log2_f32(x: f32) -> f32, single::log2
}

rounded_function! {
    /// [`log10`] for an `f32`: the nearest `f32`.
    log10_f32(x: f32) -> f32, single::log10
}

rounded_function! {
    /// [`sinh`] for an `f32`: the nearest `f32`.
    sinh_f32(x: f32) -> f32, single::sinh
}

rounded_function! {
    /// [`cosh`] for an `f32`: the nearest `f32`.
    cosh_f32(x: f32) -> f32, single::cosh
}

rounded_function! {
    /// [`tanh`] for an `f32`: the nearest `f32`.
    tanh_f32(x: f32) -> f32, single::tanh
}

rounded_function! {
    /// [`cbrt`] for an `f32`: the nearest `f32`.
    cbrt_f32(x: f32) -> f32, single::cbrt
}

rounded_function! {
    /// [`pow`] for an `f32`: the nearest `f32`.
    pow_f32(x: f32, y: f32) -> f32, single::pow
}

rounded_function! {
    /// [`hypot`] for an `f32`: the nearest `f32`.
    hypot_f32(x: f32, y: f32) -> f32, single::hypot
}

/// Whether the low part of `pair`, less and more `error`, gives the same float when added to the
/// high part: Ziv's test. That float is then the correctly rounded value of anything within
/// `error` of the pair.
#[inline(always)]
fn settled(pair: pair::Pair, error: f64) -> Option<f64> {
    let upper = pair.high + (pair.low + error);
    let lower = pair.high + (pair.low - error);
    (upper == lower).then_some(upper)
}
