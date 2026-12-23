//! The functions compiled code calls for the `math` functions, each correctly rounded (the
//! `rounded` module, roadmap 1.13.25): the result is the float nearest the exact value, so it
//! has the same bits on every platform.
//!
//! None of them can fail. Outside a function's domain the result is NaN, and past the largest
//! float it is an infinity, as IEEE 754 has it.

use crate::rounded;

/// Exports the function `$name` of the `rounded` module, for an `f64`, as `$double`, which the
/// documentation given describes, and `$narrow`, the same for an `f32`, as `$single`.
macro_rules! exported {
    (
        $(#[$documentation:meta])*
        $name:ident, $narrow:ident($($argument:ident),+), $double:ident, $single:ident
    ) => {
        $(#[$documentation])*
        #[allow(unsafe_code, reason = "exported to compiled code")]
        #[unsafe(no_mangle)]
        pub extern "C" fn $double($($argument: f64),+) -> f64 {
            rounded::$name($($argument),+)
        }

        #[doc = concat!("[`", stringify!($double), "`] for an `f32`: the nearest `f32`.")]
        ///
        /// # Example
        ///
        /// ```
        $(#[doc = concat!("let ", stringify!($argument), " = 0.5_f32;")])+
        #[doc = concat!("let single = runtime::", stringify!($single), "(")]
        $(#[doc = concat!("    ", stringify!($argument), ",")])+
        #[doc = ");"]
        #[doc = concat!("let double = runtime::", stringify!($double), "(")]
        $(#[doc = concat!("    f64::from(", stringify!($argument), "),")])+
        #[doc = ");"]
        /// assert_eq!(single, double as f32);
        /// ```
        #[allow(unsafe_code, reason = "exported to compiled code")]
        #[unsafe(no_mangle)]
        pub extern "C" fn $single($($argument: f32),+) -> f32 {
            rounded::$narrow($($argument),+)
        }
    };
}

exported! {
    /// `math.sin(x)`: the float nearest the sine of `x` radians, NaN for an infinity or NaN.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_sin_f64(0.5), 0.479_425_538_604_203);
    /// ```
    sin, sin_f32(x), baryon_rt_sin_f64, baryon_rt_sin_f32
}

exported! {
    /// `math.cos(x)`: the float nearest the cosine of `x` radians, NaN for an infinity or NaN.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_cos_f64(0.5), 0.877_582_561_890_372_8);
    /// ```
    cos, cos_f32(x), baryon_rt_cos_f64, baryon_rt_cos_f32
}

exported! {
    /// `math.tan(x)`: the float nearest the tangent of `x` radians, NaN for an infinity or NaN.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_tan_f64(0.5), 0.546_302_489_843_790_5);
    /// ```
    tan, tan_f32(x), baryon_rt_tan_f64, baryon_rt_tan_f32
}

exported! {
    /// `math.asin(x)`: the float nearest the arcsine of `x` in radians, NaN past 1.0 in size.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_asin_f64(0.5), 0.523_598_775_598_298_9);
    /// ```
    asin, asin_f32(x), baryon_rt_asin_f64, baryon_rt_asin_f32
}

exported! {
    /// `math.acos(x)`: the float nearest the arccosine of `x` in radians, NaN past 1.0 in size.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_acos_f64(0.5), 1.047_197_551_196_597_9);
    /// ```
    acos, acos_f32(x), baryon_rt_acos_f64, baryon_rt_acos_f32
}

exported! {
    /// `math.atan(x)`: the float nearest the arctangent of `x` in radians.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_atan_f64(0.5), 0.463_647_609_000_806_1);
    /// ```
    atan, atan_f32(x), baryon_rt_atan_f64, baryon_rt_atan_f32
}

exported! {
    /// `math.atan2(y, x)`: the float nearest the angle of the point `(x, y)` in radians, from -pi to pi.
    /// Its zeros and infinities follow C's `atan2`, as Python's do.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_atan2_f64(1.0, 0.5), 1.107_148_717_794_090_4);
    /// ```
    atan2, atan2_f32(y, x), baryon_rt_atan2_f64, baryon_rt_atan2_f32
}

exported! {
    /// `math.exp(x)`: the float nearest e to the power `x`, infinite past the largest float.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_exp_f64(0.5), 1.648_721_270_700_128_2);
    /// ```
    exp, exp_f32(x), baryon_rt_exp_f64, baryon_rt_exp_f32
}

exported! {
    /// `math.log(x)`: the float nearest the natural logarithm of `x`, minus infinity at zero and NaN
    /// below it.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_log_f64(0.5), -0.693_147_180_559_945_3);
    /// ```
    log, log_f32(x), baryon_rt_log_f64, baryon_rt_log_f32
}

exported! {
    /// `math.log2(x)`: the float nearest the binary logarithm of `x`, minus infinity at zero and NaN
    /// below it.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_log2_f64(0.5), -1.0);
    /// ```
    log2, log2_f32(x), baryon_rt_log2_f64, baryon_rt_log2_f32
}

exported! {
    /// `math.log10(x)`: the float nearest the decimal logarithm of `x`, minus infinity at zero and
    /// NaN below it.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_log10_f64(0.5), -0.301_029_995_663_981_2);
    /// ```
    log10, log10_f32(x), baryon_rt_log10_f64, baryon_rt_log10_f32
}

exported! {
    /// `math.sinh(x)`: the float nearest the hyperbolic sine of `x`, an infinity past the largest
    /// float.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_sinh_f64(0.5), 0.521_095_305_493_747_4);
    /// ```
    sinh, sinh_f32(x), baryon_rt_sinh_f64, baryon_rt_sinh_f32
}

exported! {
    /// `math.cosh(x)`: the float nearest the hyperbolic cosine of `x`, infinite past the largest
    /// float.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_cosh_f64(0.5), 1.127_625_965_206_380_7);
    /// ```
    cosh, cosh_f32(x), baryon_rt_cosh_f64, baryon_rt_cosh_f32
}

exported! {
    /// `math.tanh(x)`: the float nearest the hyperbolic tangent of `x`.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_tanh_f64(0.5), 0.462_117_157_260_009_74);
    /// ```
    tanh, tanh_f32(x), baryon_rt_tanh_f64, baryon_rt_tanh_f32
}

exported! {
    /// `math.cbrt(x)`: the float nearest the cube root of `x`.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_cbrt_f64(0.5), 0.793_700_525_984_099_8);
    /// ```
    cbrt, cbrt_f32(x), baryon_rt_cbrt_f64, baryon_rt_cbrt_f32
}

exported! {
    /// `x ** y`: the float nearest `x` to the power `y`. Its zeros, infinities and NaN follow C's
    /// `pow`: a power that does not exist is NaN or an infinity, never an error.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_pow_f64(2.0, 0.5), 1.414_213_562_373_095_1);
    /// ```
    pow, pow_f32(x, y), baryon_rt_pow_f64, baryon_rt_pow_f32
}

exported! {
    /// `math.hypot(x, y)`: the float nearest the square root of `x * x + y * y`, which neither
    /// overflows nor vanishes on the way. It is infinite when either is, even beside a NaN.
    ///
    /// # Example
    ///
    /// ```
    /// assert_eq!(runtime::baryon_rt_hypot_f64(1.0, 0.5), 1.118_033_988_749_895);
    /// ```
    hypot, hypot_f32(x, y), baryon_rt_hypot_f64, baryon_rt_hypot_f32
}

/// The sine and the cosine of one angle, as [`baryon_rt_sin_and_cos_f64`] returns them.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SineAndCosine {
    /// The sine.
    pub sine: f64,
    /// The cosine.
    pub cosine: f64,
}

/// `math.sin(x)` and `math.cos(x)` together, for a program that needs both: the same floats as
/// [`baryon_rt_sin_f64`] and [`baryon_rt_cos_f64`] give, in about 0.7 of the time.
///
/// # Example
///
/// ```
/// let both = runtime::baryon_rt_sin_and_cos_f64(0.5);
/// assert_eq!(both.sine, runtime::baryon_rt_sin_f64(0.5));
/// assert_eq!(both.cosine, runtime::baryon_rt_cos_f64(0.5));
/// ```
#[allow(unsafe_code, reason = "exported to compiled code")]
#[unsafe(no_mangle)]
pub extern "C" fn baryon_rt_sin_and_cos_f64(x: f64) -> SineAndCosine {
    let (sine, cosine) = rounded::sin_and_cos(x);
    SineAndCosine { sine, cosine }
}
