//! The functions compiled code calls for `math.exp`, the logarithms, `math.sin`, `math.cos`,
//! `math.asin`, `math.atan`, `math.atan2`, `math.hypot` and powers in a loop it computes eight
//! iterations of at once (the `rounded::lanes` module, roadmap 1.13.26, 1.13.28, 1.13.31, 1.13.42,
//! 1.13.44 and 4.7.48).
//!
//! Which functions a loop called never shows in its results: these give the same bits as the
//! functions of one number, for every argument and on every processor.

use crate::rounded::lanes::{self, LANES, Two};

/// Exports the function `$name` of the `lanes` module as `$export`, which the documentation given
/// describes.
macro_rules! exported_lanes {
    ($(#[$documentation:meta])* $name:ident -> $result:ty, $export:ident) => {
        $(#[$documentation])*
        #[allow(unsafe_code, reason = "exported to compiled code")]
        #[allow(
            improper_ctypes_definitions,
            reason = "both C calling conventions pass two floats in a vector register"
        )]
        #[unsafe(no_mangle)]
        pub extern "C" fn $export(
            results: &mut [$result; LANES],
            first: Two,
            second: Two,
            third: Two,
            fourth: Two,
            needed: u32,
        ) {
            lanes::$name(results, first, second, third, fourth, needed);
        }
    };
}

exported_lanes! {
    /// [`baryon_rt_exp_f64`](crate::baryon_rt_exp_f64) of eight numbers, two in each register,
    /// written to `results` in order: the same bits, in about a third of the time on a processor
    /// with AVX2 and fused multiply-add. A loop the compiler vectorizes calls it (roadmap
    /// 1.13.26).
    ///
    /// Bit `i` of `needed` says whether the caller needs the result of number `i`, counted from
    /// 0. The others get some value, and cost nothing whatever their number is.
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let mut results = [0.0; 8];
    /// runtime::baryon_rt_exp_f64x8(&mut results, pair(0.0), pair(1.0), pair(2.0), pair(3.0), 255);
    /// assert_eq!(results[5], runtime::baryon_rt_exp_f64(2.5));
    /// ```
    exp -> f64, baryon_rt_exp_f64x8
}

exported_lanes! {
    /// [`baryon_rt_log_f64`](crate::baryon_rt_log_f64) of eight numbers, as
    /// [`baryon_rt_exp_f64x8`] (roadmap 1.13.44).
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let mut results = [0.0; 8];
    /// runtime::baryon_rt_log_f64x8(&mut results, pair(1.0), pair(2.0), pair(3.0), pair(4.0), 255);
    /// assert_eq!(results[5], runtime::baryon_rt_log_f64(3.5));
    /// ```
    log -> f64, baryon_rt_log_f64x8
}

exported_lanes! {
    /// [`baryon_rt_log2_f64`](crate::baryon_rt_log2_f64) of eight numbers, as
    /// [`baryon_rt_exp_f64x8`] (roadmap 1.13.44).
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let mut results = [0.0; 8];
    /// let (a, b, c, d) = (pair(1.0), pair(2.0), pair(3.0), pair(4.0));
    /// runtime::baryon_rt_log2_f64x8(&mut results, a, b, c, d, 255);
    /// assert_eq!(results[5], runtime::baryon_rt_log2_f64(3.5));
    /// ```
    log2 -> f64, baryon_rt_log2_f64x8
}

exported_lanes! {
    /// [`baryon_rt_log10_f64`](crate::baryon_rt_log10_f64) of eight numbers, as
    /// [`baryon_rt_exp_f64x8`] (roadmap 1.13.44).
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let mut results = [0.0; 8];
    /// let (a, b, c, d) = (pair(1.0), pair(2.0), pair(3.0), pair(4.0));
    /// runtime::baryon_rt_log10_f64x8(&mut results, a, b, c, d, 255);
    /// assert_eq!(results[5], runtime::baryon_rt_log10_f64(3.5));
    /// ```
    log10 -> f64, baryon_rt_log10_f64x8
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
    /// runtime::baryon_rt_sin_f64x8(&mut results, pair(0.0), pair(1.0), pair(2.0), pair(3.0), 255);
    /// assert_eq!(results[5], runtime::baryon_rt_sin_f64(2.5));
    /// ```
    sin -> f64, baryon_rt_sin_f64x8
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
    /// runtime::baryon_rt_cos_f64x8(&mut results, pair(0.0), pair(1.0), pair(2.0), pair(3.0), 255);
    /// assert_eq!(results[5], runtime::baryon_rt_cos_f64(2.5));
    /// ```
    cos -> f64, baryon_rt_cos_f64x8
}

exported_lanes! {
    /// [`baryon_rt_sin_and_cos_f64`](crate::baryon_rt_sin_and_cos_f64) of eight numbers, as
    /// [`baryon_rt_exp_f64x8`], each sine beside its cosine: in about two thirds of the time of
    /// [`baryon_rt_sin_f64x8`] and [`baryon_rt_cos_f64x8`] (roadmap 1.13.31).
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let mut results = [[0.0; 2]; 8];
    /// runtime::baryon_rt_sin_and_cos_f64x8(
    ///     &mut results,
    ///     pair(0.0),
    ///     pair(1.0),
    ///     pair(2.0),
    ///     pair(3.0),
    ///     255,
    /// );
    /// assert_eq!(results[5][0], runtime::baryon_rt_sin_f64(2.5));
    /// assert_eq!(results[5][1], runtime::baryon_rt_cos_f64(2.5));
    /// ```
    sin_and_cos -> [f64; 2], baryon_rt_sin_and_cos_f64x8
}

exported_lanes! {
    /// [`baryon_rt_asin_f64`](crate::baryon_rt_asin_f64) of eight numbers, as
    /// [`baryon_rt_exp_f64x8`] (roadmap 4.7.48).
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.125]) };
    /// let mut results = [0.0; 8];
    /// runtime::baryon_rt_asin_f64x8(&mut results, pair(0.0), pair(0.25), pair(0.5), pair(0.75), 255);
    /// assert_eq!(results[3], runtime::baryon_rt_asin_f64(0.375));
    /// ```
    asin -> f64, baryon_rt_asin_f64x8
}

exported_lanes! {
    /// [`baryon_rt_atan_f64`](crate::baryon_rt_atan_f64) of eight numbers, as
    /// [`baryon_rt_exp_f64x8`] (roadmap 1.13.42).
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let mut results = [0.0; 8];
    /// runtime::baryon_rt_atan_f64x8(&mut results, pair(0.0), pair(1.0), pair(2.0), pair(3.0), 255);
    /// assert_eq!(results[3], runtime::baryon_rt_atan_f64(1.5));
    /// ```
    atan -> f64, baryon_rt_atan_f64x8
}

/// Exports the function `$name` of eight pairs of numbers of the `lanes` module as `$export`,
/// which the documentation given describes.
macro_rules! exported_lanes_of_two {
    ($(#[$documentation:meta])* $name:ident, $export:ident) => {
        $(#[$documentation])*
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
        pub extern "C" fn $export(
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
            lanes::$name(
                results, first, second, third, fourth, first_other, second_other, third_other,
                fourth_other, needed,
            );
        }
    };
}

exported_lanes_of_two! {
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
    /// runtime::baryon_rt_pow_f64x8(
    ///     &mut results, x[0], x[1], x[2], x[3], y[0], y[1], y[2], y[3], 255,
    /// );
    /// assert_eq!(results[3], runtime::baryon_rt_pow_f64(2.5, 0.75));
    /// ```
    pow, baryon_rt_pow_f64x8
}

exported_lanes_of_two! {
    /// [`baryon_rt_atan2_f64`](crate::baryon_rt_atan2_f64) of eight points, as
    /// [`baryon_rt_exp_f64x8`]: the ordinates in the first four registers and the abscissas in the
    /// last four (roadmap 1.13.42).
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let (y, x) = ([1.0, 2.0, 3.0, 4.0].map(pair), [0.0, -0.25, 1.0, 3.0].map(pair));
    /// let mut results = [0.0; 8];
    /// runtime::baryon_rt_atan2_f64x8(
    ///     &mut results, y[0], y[1], y[2], y[3], x[0], x[1], x[2], x[3], 255,
    /// );
    /// assert_eq!(results[3], runtime::baryon_rt_atan2_f64(2.5, 0.25));
    /// ```
    atan2, baryon_rt_atan2_f64x8
}

exported_lanes_of_two! {
    /// [`baryon_rt_hypot_f64`](crate::baryon_rt_hypot_f64) of eight pairs of sides, as
    /// [`baryon_rt_exp_f64x8`]: one side of each in the first four registers and the other in the
    /// last four (roadmap 1.13.42).
    ///
    /// # Example
    ///
    /// ```
    /// // Compiled code has the numbers in registers; here an array is read as one.
    /// let pair = |x: f64| unsafe { std::mem::transmute::<[f64; 2], _>([x, x + 0.5]) };
    /// let (x, y) = ([1.0, 2.0, 3.0, 4.0].map(pair), [0.0, -0.25, 1.0, 3.0].map(pair));
    /// let mut results = [0.0; 8];
    /// runtime::baryon_rt_hypot_f64x8(
    ///     &mut results, x[0], x[1], x[2], x[3], y[0], y[1], y[2], y[3], 255,
    /// );
    /// assert_eq!(results[3], runtime::baryon_rt_hypot_f64(2.5, 0.25));
    /// ```
    hypot, baryon_rt_hypot_f64x8
}
