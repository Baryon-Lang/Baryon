//! `exp`, `log`, `log2`, `log10`, `sin`, `cos`, the last two together, `pow`, `asin`, `atan`, `atan2`
//! and `hypot` of eight numbers at once, for loops the compiler vectorizes (roadmap 1.13.26, 1.13.28,
//! 1.13.31, 1.13.42, 1.13.44 and 4.7.48). Every result has the bits of the function of one number.
//!
//! # How the bits are kept
//!
//! There is one correctly rounded result, so any way of reaching it gives the same float. Each
//! lane runs the first step of the function of one number: the same reduction, table,
//! polynomials and error bound, so the same proof holds, with Ziv's test at the end
//! (the [parent module](super) explains both, and `rest` the step of a sine and a cosine). A lane
//! whose test fails, about one in a thousand, is given to the function of one number, and so is a
//! lane whose argument that function would send down another branch: a NaN, a huge or tiny number,
//! a result below the normal floats.
//!
//! # Which processors
//!
//! The lanes need fused multiply-add. x86-64 processors with AVX2 compute four lanes in one
//! instruction and arm64 ones two; an x86-64 processor without either computes the eight
//! results one by one. AVX-512 was measured too, eight lanes to an instruction: it took the time
//! series benchmark of row 1.13.26 from 1.01 to 0.96 seconds, which did not justify a third copy
//! of the code to test.
//!
//! # Lanes that are not needed
//!
//! A loop may need the function for some of its eight numbers only. Bit `i` of `needed` says
//! whether lane `i` is: one that is not gets some value, and never costs a call of the function of
//! one number, whatever its argument.
//!
//! # How the lanes arrive
//!
//! In four vector registers of two floats each, eight for the two arguments of `pow`, which every
//! x86-64 and arm64 processor has and both C calling conventions pass, so a program built for any
//! processor can call these. Through memory, four small stores read back as two wide loads would
//! cost more than the arithmetic.

mod arcsine_steps;
#[cfg(target_arch = "x86_64")]
mod avx2;
mod logarithm_steps;
#[cfg(target_arch = "aarch64")]
mod neon;
mod point_steps;
mod steps;
#[cfg(test)]
mod tests;
mod whole_steps;

use super::inverse_tables::{ARCSINES as ROWS, ARCTANGENTS as FEWER};
use super::pair::Pair;

/// The numbers in one call.
pub(crate) const LANES: usize = 8;

/// `1.5 * 2**52`: adding it to a number below `2**51` in size rounds that to a whole number, which
/// the last bits of the sum then hold.
const SHIFT: f64 = 6_755_399_441_055_744.0;

/// The largest float below the normal ones, and infinity: a logarithm's or a power's lane takes the
/// numbers between them.
const NORMAL: (f64, f64) = (f64::from_bits(0x000f_ffff_ffff_ffff), f64::INFINITY);

/// The arctangents of `k / 64`, for `k` to 64, in a table whose length is a power of two.
static ARCTANGENTS: [Pair; 128] = {
    let mut table = [Pair::from_bits(0, 0); 128];
    let mut index = 0;
    while index < FEWER.len() {
        table[index] = FEWER[index];
        index += 1;
    }
    table
};

/// The polynomials of the arcsine's table, turned: entry `k` holds for each row its coefficients
/// `2 * k` and `2 * k + 1`, in a table whose length is a power of two.
static ARCSINES: [[Pair; 16]; 6] = {
    let mut table = [[Pair::from_bits(0, 0); 16]; 6];
    let mut place = 0;
    while place < 6 * ROWS.len() {
        let (pair, row) = (place / ROWS.len(), place % ROWS.len());
        table[pair][row] = Pair {
            high: ROWS[row][2 * pair],
            low: ROWS[row][2 * pair + 1],
        };
        place += 1;
    }
    table
};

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
fn finish<Result>(
    results: &mut [Result; LANES],
    arguments: Arguments,
    settled: u32,
    function: fn(f64) -> Result,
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

/// The sine and the cosine of `x`, side by side as the function of eight numbers writes them.
fn sine_beside_cosine(x: f64) -> [f64; 2] {
    super::sin_and_cos(x).into()
}

/// Defines `$name`, which runs `$fast` where the processor has what it needs and `$function` lane
/// by lane elsewhere, for the lanes `needed` marks.
///
/// The four registers are parameters of their own: an array of them would go through memory.
macro_rules! lanes_function {
    ($(#[$documentation:meta])* $name:ident -> $result:ty, $fast:ident, $function:path) => {
        $(#[$documentation])*
        #[inline]
        pub(crate) fn $name(
            results: &mut [$result; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            needed: u32,
        ) {
            #[cfg(target_arch = "x86_64")]
            #[allow(unsafe_code, reason = "calls code for processor features it checked for")]
            if std::arch::is_x86_feature_detected!("avx2")
                && std::arch::is_x86_feature_detected!("fma")
            {
                // SAFETY: the processor has AVX2 and fused multiply-add, all the function needs.
                unsafe { avx2::$fast(results, first, second, third, fourth, needed) }
            } else {
                finish(results, [first, second, third, fourth], !needed, $function);
            }
            #[cfg(target_arch = "aarch64")]
            #[allow(unsafe_code, reason = "calls code for a feature every arm64 processor has")]
            // SAFETY: every processor this target runs on has NEON, all the function needs.
            unsafe {
                neon::$fast(results, first, second, third, fourth, needed);
            }
        }
    };
}

lanes_function! {
    /// [`exp`](super::exp) of eight numbers, written to `results`: the same bits.
    exp -> f64, exps, super::exp
}

lanes_function! {
    /// [`log`](super::log) of eight numbers, written to `results`: the same bits.
    log -> f64, logs, super::log
}

lanes_function! {
    /// [`log2`](super::log2) of eight numbers, written to `results`: the same bits.
    log2 -> f64, binary_logs, super::log2
}

lanes_function! {
    /// [`log10`](super::log10) of eight numbers, written to `results`: the same bits.
    log10 -> f64, decimal_logs, super::log10
}

lanes_function! {
    /// [`sin`](super::sin) of eight numbers, written to `results`: the same bits.
    sin -> f64, sines, super::sin
}

lanes_function! {
    /// [`cos`](super::cos) of eight numbers, written to `results`: the same bits.
    cos -> f64, cosines, super::cos
}

lanes_function! {
    /// [`asin`](super::asin) of eight numbers, written to `results`: the same bits.
    asin -> f64, arcsines, super::asin
}

lanes_function! {
    /// [`atan`](super::atan) of eight numbers, written to `results`: the same bits.
    atan -> f64, arctangents, super::atan
}

lanes_function! {
    /// [`sin_and_cos`](super::sin_and_cos) of eight numbers, each sine beside its cosine in
    /// `results`: the same bits.
    sin_and_cos -> [f64; 2], sines_and_cosines, sine_beside_cosine
}

/// Defines `$name` as [`lanes_function`] does, of eight pairs of numbers: the first of each in the
/// first four registers and the second in the last four.
macro_rules! lanes_function_of_two {
    ($(#[$documentation:meta])* $name:ident, $fast:ident, $function:path) => {
        $(#[$documentation])*
        #[inline]
        #[allow(
            clippy::too_many_arguments,
            reason = "an array of registers would go through memory"
        )]
        pub(crate) fn $name(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            first_other: Two,
            second_other: Two,
            third_other: Two,
            fourth_other: Two,
            needed: u32,
        ) {
            #[cfg(target_arch = "x86_64")]
            #[allow(unsafe_code, reason = "calls code for processor features it checked for")]
            if std::arch::is_x86_feature_detected!("avx2")
                && std::arch::is_x86_feature_detected!("fma")
            {
                // SAFETY: the processor has AVX2 and fused multiply-add, all the function needs.
                unsafe {
                    avx2::$fast(
                        results, first, second, third, fourth, first_other, second_other,
                        third_other, fourth_other, needed,
                    );
                }
            } else {
                let ones = [first, second, third, fourth];
                let others = [first_other, second_other, third_other, fourth_other];
                finish_two(results, ones, others, !needed, $function);
            }
            #[cfg(target_arch = "aarch64")]
            #[allow(unsafe_code, reason = "calls code for a feature every arm64 processor has")]
            // SAFETY: every processor this target runs on has NEON, all the function needs.
            unsafe {
                neon::$fast(
                    results, first, second, third, fourth, first_other, second_other,
                    third_other, fourth_other, needed,
                );
            }
        }
    };
}

lanes_function_of_two! {
    /// [`pow`](super::pow) of eight pairs of numbers, the bases in the first four registers and the
    /// exponents in the last four, written to `results`: the same bits.
    pow, powers, super::pow
}

lanes_function_of_two! {
    /// [`atan2`](super::atan2) of eight points, the ordinates in the first four registers and the
    /// abscissas in the last four, written to `results`: the same bits.
    atan2, angles, super::atan2
}

lanes_function_of_two! {
    /// [`hypot`](super::hypot) of eight pairs of sides, one of each in the first four registers and
    /// the other in the last four, written to `results`: the same bits.
    hypot, hypotenuses, super::hypot
}
