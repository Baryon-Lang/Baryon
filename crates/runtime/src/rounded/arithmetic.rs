//! The two ways the fast steps multiply and add: with one rounding on a processor that has fused
//! multiply-add, and with two on one that has not.

/// How a fast step computes `a * b + c`. A function generic over it is compiled once for each
/// implementor.
pub(super) trait Arithmetic: Copy {
    /// Whether [`multiply_add`](Self::multiply_add) rounds once. A fast step reads it where the
    /// two ways need different steps, not only a different instruction.
    const FUSED: bool;

    /// `a * b + c`, rounded once or twice.
    fn multiply_add(self, a: f64, b: f64, c: f64) -> f64;

    /// The exact difference between `a * b` and `product`, the float nearest it, unless the
    /// difference is below the smallest float.
    fn product_error(self, a: f64, b: f64, product: f64) -> f64;
}

/// Fused multiply-add: one rounding.
///
/// Used only in code compiled for a processor that has the instruction. Elsewhere it would still
/// be right, but the C library would compute it in software, many times slower.
#[derive(Clone, Copy)]
pub(super) struct Fused;

impl Arithmetic for Fused {
    const FUSED: bool = true;

    #[inline(always)]
    fn multiply_add(self, a: f64, b: f64, c: f64) -> f64 {
        a.mul_add(b, c)
    }

    #[inline(always)]
    fn product_error(self, a: f64, b: f64, product: f64) -> f64 {
        a.mul_add(b, -product)
    }
}

/// The arithmetic for steps that are compiled once rather than for each kind of processor: the
/// one every processor of the target has the instructions for.
#[cfg(target_arch = "x86_64")]
pub(super) use Separate as Portable;

/// The arithmetic for steps that are compiled once rather than for each kind of processor: the
/// one every processor of the target has the instructions for.
#[cfg(not(target_arch = "x86_64"))]
pub(super) use Fused as Portable;

/// A multiplication and an addition, each rounded.
#[cfg(any(target_arch = "x86_64", test))]
#[derive(Clone, Copy)]
pub(super) struct Separate;

#[cfg(any(target_arch = "x86_64", test))]
impl Arithmetic for Separate {
    const FUSED: bool = false;

    #[inline(always)]
    fn multiply_add(self, a: f64, b: f64, c: f64) -> f64 {
        a * b + c
    }

    /// Dekker's method: each factor splits into halves of 26 bits, whose products are exact.
    #[inline(always)]
    fn product_error(self, a: f64, b: f64, product: f64) -> f64 {
        let (a_high, a_low) = halves(a);
        let (b_high, b_low) = halves(b);
        a_low * b_low + (a_low * b_high + (a_high * b_low + (a_high * b_high - product)))
    }
}

/// `value` as the sum of two floats of at most 26 bits each (Veltkamp's splitting). `value` is
/// below `2**996` in size, or the multiplication overflows.
#[cfg(any(target_arch = "x86_64", test))]
#[inline(always)]
fn halves(value: f64) -> (f64, f64) {
    /// `2**27 + 1`.
    const SPLITTER: f64 = 134_217_729.0;
    let scaled = SPLITTER * value;
    let high = scaled + (value - scaled);
    (high, value - high)
}

/// 2 to the power `exponent`, from -1022 to 1023. The error bounds are written with it.
pub(super) const fn power_of_two(exponent: i32) -> f64 {
    f64::from_bits(((1023 + exponent).unsigned_abs() as u64) << 52)
}
