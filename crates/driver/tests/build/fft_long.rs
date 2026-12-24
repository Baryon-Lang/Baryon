//! The transforms of long vectors in the `fft` module (roadmap 3.10.12). From 65536 points on, and
//! past 131072 for a power of two, they work in two steps on every core, and must give the bits of
//! the short transform's passes, since programs compare and store their results.

use super::examples::prints;

/// `fft` and `ifft` of a long vector equal exactly the first column of `fft2` and `ifft2` of it
/// beside a column of zeros, which `fft_lines` transforms in one step with the short transform's
/// bits; `ifft2` divides by the two columns too, so it is doubled. `rfft` equals
/// exactly `fft` of the same numbers as complex ones, and `irfft` of what it gives is within a
/// rounding of `ifft2`, which multiplies by 1 / n where `irfft` divides. The lengths take every
/// path: powers of two to an even and an odd power; passes of radix 2, 3, 4 and 5 with the last
/// group of columns, or of rows, part full; and a prime, through Bluestein's algorithm, whose
/// inputs above 2⁵⁰⁰ are scaled.
#[test]
fn a_long_transform_is_that_of_a_column_to_the_bit() {
    let program = r"from fft import fft, fft2, ifft, ifft2, irfft, rfft
from random import Philox


def same(a: Array[complex128, 1], b: Array[complex128, 2], factor: f64) -> bool:
    for i in range(len(a)):
        if a[i] != b[i, 0] * factor:
            return False
    return len(a) == b.shape[0]


def beside_zeros(x: Array[complex128, 1]) -> Array[complex128, 2]:
    result = Array.zeros((len(x), 2), complex128)
    result[:, 0] = x
    return result


def main():
    draws = Philox(31012)
    for n, scale in [
        (131072, 1.0), (262144, 1.0), (524288, 1.0), (65610, 1.0), (100000, 1.0), (32771, 1.0),
        (131101, 1.0), (131101, 1e200),
    ]:
        x = Array.zeros(n, complex128)
        samples = Array.zeros(n)
        for i in range(n):
            samples[i] = draws.uniform() - 0.5
            x[i] = complex(samples[i], draws.uniform() - 0.5) * scale
        column = beside_zeros(x)
        for i in range(n):
            x[i] = complex(samples[i], 0.0)
        whole = fft(x)
        half = rfft(samples)
        real = True
        for k in range(1, (n + 1) // 2):
            real = real and half[k] == whole[k]
            whole[n - k] = half[k].conjugate()
        whole[0] = complex(whole[0].real, 0.0)
        if n % 2 == 0:
            whole[n // 2] = complex(whole[n // 2].real, 0.0)
        summed = ifft2(beside_zeros(whole))
        back = irfft(half, n)
        for i in range(n):
            real = real and abs(back[i] - 2.0 * summed[i, 0].real) <= 1e-16
            x[i] = column[i, 0]
        print(
            n, same(fft(x), fft2(column), 1.0), same(ifft(x), ifft2(column), 2.0), real,
        )
";
    let printed = "\
131072 True True True
262144 True True True
524288 True True True
65610 True True True
100000 True True True
32771 True True True
131101 True True True
131101 True True True
";
    prints("fft-long", program, printed).unwrap();
}
