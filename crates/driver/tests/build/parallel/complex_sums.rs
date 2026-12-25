//! Sums of complex numbers in `prange` loops (roadmap 1.9.2252).

use super::prints;
use std::io;

/// `+=` and `-=` of a `complex128`, a `complex64` and a type parameter give the bits of two sums,
/// one of the real parts and one of the imaginary parts, whatever the number of iterations; and a
/// loop of none leaves the variable as it was, the signs of its zeros included.
#[test]
fn a_complex_sum_is_the_sums_of_its_parts() -> io::Result<()> {
    prints(
        "parallel-complex-sums",
        r"import math


def total[T: Number](values: Array[T, 1], start: T) -> T:
    sum = start
    for i in prange(len(values)):
        sum += values[i]
    return sum


def wrong(n: int) -> int:
    wide: Array[complex128, 1] = Array.zeros(n)
    for i in range(n):
        wide[i] = complex(math.sin(1.0 * i) / 3.0, math.cos(0.7 * i) * 1e3)
    narrow = wide.astype(complex64)
    real = 0.1
    imaginary = -0.3
    real_32 = f32(0.0)
    imaginary_32 = f32(0.0)
    turned = 1.0 + 0.0j
    left = 1.0
    right = 0.0
    for i in prange(n):
        real += wide[i].real
        imaginary += wide[i].imag
        real_32 += narrow[i].real
        imaginary_32 += narrow[i].imag
        turned -= wide[i] * 1j
        left += wide[i].imag
        right -= wide[i].real
    count = 0
    if total(wide, 0.1 - 0.3j) != complex(real, imaginary):
        count += 1
    found = total(narrow, complex64(0.0))
    if found.real != real_32 or found.imag != imaginary_32:
        count += 1
    if turned != complex(left, right):
        count += 1
    return count


def main():
    print(wrong(1), wrong(2), wrong(1000), wrong(100_003))
    z = complex(-0.0, 2.5)
    for i in prange(0):
        z += 1.0
    print(z)
    for i in prange(4):
        z += i
        z -= 0.5j
    print(z)
",
        "0 0 0 0\n(-0+2.5j)\n(6+0.5j)\n",
    )
}
