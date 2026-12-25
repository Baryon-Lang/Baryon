//! Reductions of numbers with units in `prange` and `simd` loops (roadmap 4.5.9).

use super::prints;
use std::io;

/// `+=`, `-=`, `*=`, `min` and `max` of a quantity give what the same loop over its numbers
/// gives, bit for bit, with each value converted to the variable's unit first, as outside a loop.
#[test]
fn a_quantity_reduces_as_its_number_does() -> io::Result<()> {
    prints(
        "parallel-quantities",
        r#"from astrobaryon import units as u


def with_units(a: Array[f64, 1]) -> tuple[f64, f64, f64, f64, f64]:
    total = 1.5 * u.km
    left = 1.0 * u.s
    low = 3.0 * u.km
    high: Quantity[u.m] = 0.0 * u.m
    grown = 2.0 * u.kg
    for i in prange(len(a)):
        x = a[i] * u.m
        total += x
        left -= x / (3.0 * u.m / u.s)
        low = min(low, x)
        high = max(high, x)
        grown *= 1.0 + a[i] * 1e-6
    return total.value, left.value, low.value, high.value, grown.value


def as_numbers(a: Array[f64, 1]) -> tuple[f64, f64, f64, f64, f64]:
    total = 1.5
    left = 1.0
    low = 3.0
    high = 0.0
    grown = 2.0
    for i in prange(len(a)):
        x = a[i]
        total += x * 0.001
        left -= x / 3.0
        low = min(low, x * 0.001)
        high = max(high, x)
        grown *= 1.0 + a[i] * 1e-6
    return total, left, low, high, grown


def in_lanes(a: Array[f64, 1]) -> bool:
    total = 0.0 * u.m
    plain = 0.0
    for i in simd(range(len(a))):
        total += a[i] * u.m
    for i in simd(range(len(a))):
        plain += a[i]
    return total.value == plain


def main():
    a = Array.zeros(100_000)
    for i in range(len(a)):
        a[i] = 1.0 / f64(i % 1000 + 1)
    print(with_units(a) == as_numbers(a), in_lanes(a))
    whole = Array([1.0, 2.0, 4.0])
    time = 1.0 * u.minute
    for i in prange(3):
        time += whole[i] * u.hour
    print(time)
    total, left, low, high, grown = with_units(whole)
    print(total * u.km, low, high, grown > 2.0)
"#,
        "True True\n421.0 min\n1.507 km 0.001 4.0 True\n",
    )
}
