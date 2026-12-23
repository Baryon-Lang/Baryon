//! The functions compiled code calls for `math.exp`, `math.sin`, `math.cos` and powers in a loop
//! it computes eight iterations of at once (the `rounded::lanes` module, roadmap 1.13.26 and
//! 1.13.28).
//!
//! Which functions a loop called never shows in its results: these give the same bits as the
//! functions of one number, for every argument and on every processor.

use crate::rounded::lanes::{self, LANES, Two};

/// Exports the function `$name` of the `lanes` module as `$export`, which the documentation given
/// describes.
macro_rules! exported_lanes {
    ($(#[$documentation:meta])* $name:ident, $export:ident) => {
        $(#[$documentation])*
        #[allow(unsafe_code, reason = "exported to compiled code")]
        #[allow(
            improper_ctypes_definitions,
            reason = "both C calling conventions pass two floats in a vector register"
        )]
        #[unsafe(no_mangle)]
        pub extern "C" fn $export(
            results: &mut [f64; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
        ) {
            lanes::$name(results, first, second, third, fourth);
        }
    };
}

exported_lanes! {
    /// [`baryon_rt_exp_f64`](crate::baryon_rt_exp_f64) of eight numbers, two in each register,
    /// written to `results` in order: the same bits, in about a third of the time on a processor
    /// with AVX2 and fused multiply-add. A loop the compiler vectorizes calls it (roadmap
    /// 1.13.26).
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let mut results = [0.0; 8];
    /// runtime::baryon_rt_exp_f64x8(&mut results, pair(0.0), pair(1.0), pair(2.0), pair(3.0));
    /// assert_eq!(results[5], runtime::baryon_rt_exp_f64(2.5));
    /// ```
    exp, baryon_rt_exp_f64x8
}

exported_lanes! {
    /// [`baryon_rt_sin_f64`](crate::baryon_rt_sin_f64) of eight numbers, as
    /// [`baryon_rt_exp_f64x8`].
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let mut results = [0.0; 8];
    /// runtime::baryon_rt_sin_f64x8(&mut results, pair(0.0), pair(1.0), pair(2.0), pair(3.0));
    /// assert_eq!(results[5], runtime::baryon_rt_sin_f64(2.5));
    /// ```
    sin, baryon_rt_sin_f64x8
}

exported_lanes! {
    /// [`baryon_rt_cos_f64`](crate::baryon_rt_cos_f64) of eight numbers, as
    /// [`baryon_rt_exp_f64x8`].
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let mut results = [0.0; 8];
    /// runtime::baryon_rt_cos_f64x8(&mut results, pair(0.0), pair(1.0), pair(2.0), pair(3.0));
    /// assert_eq!(results[5], runtime::baryon_rt_cos_f64(2.5));
    /// ```
    cos, baryon_rt_cos_f64x8
}

/// [`baryon_rt_pow_f64`](crate::baryon_rt_pow_f64) of eight pairs of numbers, as
/// [`baryon_rt_exp_f64x8`]: the bases in the first four registers and the exponents in the last
/// four (roadmap 1.13.28).
///
/// # Example
///
/// ```
/// // Compiled code has the numbers in registers; here an array is read as one.
/// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
/// let (x, y) = ([1.0, 2.0, 3.0, 4.0].map(pair), [0.0, 0.25, 1.0, 3.0].map(pair));
/// let mut results = [0.0; 8];
/// runtime::baryon_rt_pow_f64x8(&mut results, x[0], x[1], x[2], x[3], y[0], y[1], y[2], y[3]);
/// assert_eq!(results[3], runtime::baryon_rt_pow_f64(2.5, 0.75));
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[allow(
    improper_ctypes_definitions,
    reason = "both C calling conventions pass two floats in a vector register"
)]
#[allow(
    clippy::too_many_arguments,
    reason = "an array of registers would go through memory"
)]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_pow_f64x8(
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
    lanes::pow(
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
