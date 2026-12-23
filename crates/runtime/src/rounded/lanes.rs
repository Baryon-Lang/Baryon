//! `exp`, `sin`, `cos` and `pow` of eight numbers at once, for loops the compiler vectorizes
//! (roadmap 1.13.26 and 1.13.28). Every result has the bits of the function of one number.
//!
//! # How the bits are kept
//!
//! There is one correctly rounded result, so any way of reaching it gives the same float. Each
//! lane runs the fast step of the function of one number: the same reduction, table,
//! polynomials and error bound, so the same proof holds, with Ziv's test at the end
//! (the [parent module](super) explains both). A lane whose test fails, about one in a thousand,
//! is given to the function of one number, and so is a lane whose argument that function would
//! send down another branch: a NaN, a huge or tiny number, a result below the normal floats.
//!
//! # Which processors
//!
//! The lanes need fused multiply-add. x86-64 processors with AVX2 compute four lanes in one
//! instruction and arm64 ones two; an x86-64 processor without either computes the eight
//! results one by one. AVX-512 was measured too, eight lanes to an instruction: it took the time
//! series benchmark of row 1.13.26 from 1.01 to 0.96 seconds, which did not justify a third copy
//! of the code to test.
//!
//! # How the lanes arrive
//!
//! In four vector registers of two floats each, eight for the two arguments of `pow`, which every
//! x86-64 and arm64 processor has and both C calling conventions pass, so a program built for any
//! processor can call these. Through memory, four small stores read back as two wide loads would
//! cost more than the arithmetic.

#[cfg(target_arch = "x86_64")]
mod avx2;
#[cfg(target_arch = "aarch64")]
mod neon;
mod steps;
#[cfg(test)]
mod tests;

/// The numbers in one call.
pub(crate) const LANES: usize = 8;

/// `1.5 * 2**52`: adding it to a number below `2**51` in size rounds that to a whole number, which
/// the last bits of the sum then hold.
const SHIFT: f64 = 6_755_399_441_055_744.0;

/// Two floats in one register, as compiled code passes them.
#[cfg(target_arch = "x86_64")]
pub(crate) use std::arch::x86_64::__m128d as Two;

/// Two floats in one register, as compiled code passes them.
#[cfg(target_arch = "aarch64")]
pub(crate) use std::arch::aarch64::float64x2_t as Two;

/// The eight arguments, in the order of the loop.
pub(crate) type Arguments = [Two; LANES / 2];

/// Replaces each lane of `results` that `settled` does not mark, bit `i` for lane `i`, by
/// `function` of its argument.
///
/// Out of line, so the registers it needs do not burden the fast step.
#[cold]
#[inline(never)]
fn finish(
    results: &mut [f64; LANES],
    arguments: Arguments,
    settled: u32,
    function: fn(f64) -> f64,
) {
    for (lane, (result, argument)) in results.iter_mut().zip(spread(arguments)).enumerate() {
        if settled >> lane & 1 == 0 {
            *result = function(argument);
        }
    }
}

/// [`finish`] for a `function` of two numbers, the lanes of `bases` and of `exponents`.
#[cold]
#[inline(never)]
fn finish_two(
    results: &mut [f64; LANES],
    bases: Arguments,
    exponents: Arguments,
    settled: u32,
    function: fn(f64, f64) -> f64,
) {
    let arguments = spread(bases).into_iter().zip(spread(exponents));
    for (lane, (result, (base, exponent))) in results.iter_mut().zip(arguments).enumerate() {
        if settled >> lane & 1 == 0 {
            *result = function(base, exponent);
        }
    }
}

/// The eight arguments as an array.
#[inline]
fn spread(arguments: Arguments) -> [f64; LANES] {
    #[allow(unsafe_code, reason = "a register's lanes are read as plain floats")]
    // SAFETY: a register is two floats, the first at the lower address, on both architectures, so
    // four of them have the size and the layout of eight floats, and any bits are a float.
    unsafe {
        std::mem::transmute::<Arguments, [f64; LANES]>(arguments)
    }
}

/// Defines `$name`, which runs `$fast` where the processor has what it needs and `$function` lane
/// by lane elsewhere.
///
/// The four registers are parameters of their own: an array of them would go through memory.
macro_rules! lanes_function {
    ($(#[$documentation:meta])* $name:ident, $fast:ident, $function:path) => {
        $(#[$documentation])*
        #[inline]
        pub(crate) fn $name(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
        ) {
            #[cfg(target_arch = "x86_64")]
            #[allow(unsafe_code, reason = "calls code for processor features it checked for")]
            if std::arch::is_x86_feature_detected!("avx2")
                && std::arch::is_x86_feature_detected!("fma")
            {
                // SAFETY: the processor has AVX2 and fused multiply-add, all the function needs.
                unsafe { avx2::$fast(results, first, second, third, fourth) }
            } else {
                finish(results, [first, second, third, fourth], 0, $function);
            }
            #[cfg(target_arch = "aarch64")]
            #[allow(unsafe_code, reason = "calls code for a feature every arm64 processor has")]
            // SAFETY: every processor this target runs on has NEON, all the function needs.
            unsafe {
                neon::$fast(results, first, second, third, fourth);
            }
        }
    };
}

lanes_function! {
    /// [`exp`](super::exp) of eight numbers, written to `results`: the same bits.
    exp, exps, super::exp
}

lanes_function! {
    /// [`sin`](super::sin) of eight numbers, written to `results`: the same bits.
    sin, sines, super::sin
}

lanes_function! {
    /// [`cos`](super::cos) of eight numbers, written to `results`: the same bits.
    cos, cosines, super::cos
}

/// [`pow`](super::pow) of eight pairs of numbers, the bases in the first four registers and the
/// exponents in the last four, written to `results`: the same bits.
#[inline]
#[allow(
    clippy::too_many_arguments,
    reason = "an array of registers would go through memory"
)]
pub(crate) fn pow(
    results: &mut [f64; LANES],
    first: Two,
    second: Two,
    third: Two,
    fourth: Two,
    first_exponents: Two,
    second_exponents: Two,
    third_exponents: Two,
    fourth_exponents: Two,
) {
    #[cfg(target_arch = "x86_64")]
    #[allow(
        unsafe_code,
        reason = "calls code for processor features it checked for"
    )]
    if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
        // SAFETY: the processor has AVX2 and fused multiply-add, all the function needs.
        unsafe {
            avx2::powers(
                results,
                first,
                second,
                third,
                fourth,
                first_exponents,
                second_exponents,
                third_exponents,
                fourth_exponents,
            );
        }
    } else {
        let bases = [first, second, third, fourth];
        let exponents = [
            first_exponents,
            second_exponents,
            third_exponents,
            fourth_exponents,
        ];
        finish_two(results, bases, exponents, 0, super::pow);
    }
    #[cfg(target_arch = "aarch64")]
    #[allow(
        unsafe_code,
        reason = "calls code for a feature every arm64 processor has"
    )]
    // SAFETY: every processor this target runs on has NEON, all the function needs.
    unsafe {
        neon::powers(
            results,
            first,
            second,
            third,
            fourth,
            first_exponents,
            second_exponents,
            third_exponents,
            fourth_exponents,
        );
    }
}
