//! Numbers with a fixed count of digits after the point, `f"{x:.3f}"`, written exactly and
//! quickly.
//!
//! An `f64` is a whole number `m` of at most 53 bits times a power of two. For the values and
//! precisions programs print, `m * 10^precision` fits in 128 bits, so the digits come from one
//! multiplication and one shift, whose dropped bits say exactly which way to round. Everything
//! else goes to Rust's formatting, which works digit by digit at any size and gives the same
//! text.

/// The largest precision [`write()`] takes: `2^53 * 10^17` fits in 110 bits.
const MOST_DIGITS: usize = 17;

/// Appends `value`, not negative, to `text` with `precision` digits after the point, rounded
/// to the nearest with ties to even as Python rounds, and says whether it did: `false`, with
/// nothing written, for a value or a precision too large for the quick way.
pub(super) fn write(text: &mut String, value: f64, precision: usize) -> bool {
    let Some(scaled) = scaled(value, precision) else {
        return false;
    };
    // Written from the last digit back: the digits after the point, the point, the rest.
    let mut buffer = [b'0'; 40];
    let mut at = buffer.len();
    let mut left = scaled;
    let mut written = 0;
    while left > 0 || written <= precision {
        if written == precision && precision > 0 {
            at -= 1;
            buffer[at] = b'.';
        }
        at -= 1;
        // A digit, so nothing is cut off.
        buffer[at] = b'0' + u8::try_from(left % 10).unwrap_or(0);
        left /= 10;
        written += 1;
    }
    text.push_str(str::from_utf8(&buffer[at..]).unwrap_or_default());
    true
}

/// `value * 10^precision` rounded to the nearest whole number, ties to even, or `None` when it
/// does not fit in 64 bits or the steps to it do not fit in 128.
fn scaled(value: f64, precision: usize) -> Option<u64> {
    if value == 0.0 {
        return Some(0);
    }
    let bits = value.to_bits();
    let exponent = u32::try_from(bits >> 52).ok()?;
    // A subnormal number has no leading one, and one of 2^53 or more has no fraction.
    if precision > MOST_DIGITS || exponent == 0 || exponent >= 1075 {
        return None;
    }
    let whole = u128::from(bits & ((1 << 52) - 1) | 1 << 52);
    let product = whole * 10_u128.pow(u32::try_from(precision).ok()?);
    let shift = 1075 - exponent;
    if shift > 111 {
        // Less than half of the last digit: the product has at most 110 bits.
        return Some(0);
    }
    let kept = u64::try_from(product >> shift).ok()?;
    let dropped = product & ((1 << shift) - 1);
    let half = 1 << (shift - 1);
    let up = dropped > half || (dropped == half && kept % 2 == 1);
    kept.checked_add(u64::from(up))
}

#[cfg(test)]
mod tests {
    use super::write;

    /// What [`write()`] makes of `value`, or Rust's own text where it declines.
    fn written(value: f64, precision: usize) -> String {
        let mut text = String::new();
        if !write(&mut text, value, precision) {
            assert!(text.is_empty());
            return format!("{value:.precision$}");
        }
        text
    }

    #[test]
    fn rounds_ties_to_even_and_keeps_every_digit() {
        assert_eq!(written(0.0, 0), "0");
        assert_eq!(written(0.0, 3), "0.000");
        assert_eq!(written(0.5, 0), "0");
        assert_eq!(written(1.5, 0), "2");
        assert_eq!(written(2.5, 0), "2");
        assert_eq!(written(0.125, 2), "0.12");
        assert_eq!(written(0.375, 2), "0.38");
        assert_eq!(written(9.9996, 3), "10.000");
        assert_eq!(written(0.000_4, 3), "0.000");
        assert_eq!(written(12_345.678_9, 2), "12345.68");
    }

    #[test]
    fn agrees_with_the_exact_formatting_everywhere() {
        // A fixed walk over the bit patterns of every size of number.
        let mut bits = 0x9E37_79B9_7F4A_7C15_u64;
        for step in 0..200_000_usize {
            bits = bits.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(1);
            // Half of them between 2^-32 and 2^32, where most printed numbers are.
            let value = if step % 2 == 0 {
                f64::from_bits(bits >> 1)
            } else {
                let exponent = 1023 - 32 + (bits >> 52) % 64;
                f64::from_bits(bits & ((1 << 52) - 1) | exponent << 52)
            };
            if value.is_finite() {
                let precision = step / 2 % 20;
                assert_eq!(
                    written(value, precision),
                    format!("{value:.precision$}"),
                    "{value:e} with {precision} digits"
                );
            }
        }
        // Exact ties, whose rounding only the even rule decides.
        for eighths in 0..4_000_u32 {
            let value = f64::from(eighths) / 8.0;
            for precision in 0..4 {
                assert_eq!(written(value, precision), format!("{value:.precision$}"));
            }
        }
    }
}
