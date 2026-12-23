//! The two-dimensional transforms of the `fft` module against its one-dimensional ones (roadmap
//! 4.2.9.5). They transform many lines at a time on every core, and must give the bits that each
//! line gets alone, since programs compare and store their results.

use super::examples::prints;

/// `fft2`, `rfft2` and `irfft2` equal exactly `fft`, `rfft`, `ifft` and `irfft` of each row and
/// each column in turn, and `ifftn` of a matrix equals `ifftn` of it as the one layer of a rank-3
/// array, which takes each line alone; the entries of `rfft2` whose sums are real have no
/// imaginary part. The lengths take every path: a power of two, passes of radix 2, 3, 4, 5, 7 and
/// 11, a prime above 23 through Bluestein's algorithm, and 1; and fewer lines than are taken
/// together, a whole number of groups, and a group left part full.
#[test]
fn transforms_of_a_matrix_are_those_of_its_lines_to_the_bit() {
    let program = r"from fft import fft, fft2, ifft, ifftn, irfft, irfft2, rfft, rfft2
from random import Philox


def same(a: Array[complex128, 2], b: Array[complex128, 2]) -> bool:
    if a.shape[0] != b.shape[0] or a.shape[1] != b.shape[1]:
        return False
    for i in range(a.shape[0]):
        for j in range(a.shape[1]):
            if a[i, j] != b[i, j]:
                return False
    return True


def by_lines(x: Array[complex128, 2]) -> Array[complex128, 2]:
    result = x.copy()
    for i in range(x.shape[0]):
        result[i, :] = fft(result[i, :].copy())
    for j in range(x.shape[1]):
        result[:, j] = fft(result[:, j].copy())
    return result


def inverse_by_lines(x: Array[complex128, 2]) -> Array[complex128, 2]:
    layer = Array.zeros((1, x.shape[0], x.shape[1]), complex128)
    layer[0, :, :] = x
    transformed = ifftn(layer)
    return transformed[0, :, :].copy()


def main():
    draws = Philox(4295)
    for rows, columns in [
        (1, 1), (1, 8), (4, 1), (3, 29), (32, 6), (33, 64), (64, 33), (40, 35), (31, 77), (58, 45),
    ]:
        x = Array.zeros((rows, columns), complex128)
        image = Array.zeros((rows, columns))
        for i in range(rows):
            for j in range(columns):
                x[i, j] = complex(draws.uniform() - 0.5, draws.uniform() - 0.5)
                image[i, j] = draws.uniform()
        half = Array.zeros((rows, columns // 2 + 1), complex128)
        for i in range(rows):
            half[i, :] = rfft(image[i, :].copy())
        spectrum = half.copy()
        for j in range(half.shape[1]):
            spectrum[:, j] = fft(half[:, j].copy())
        for i in [0, rows // 2]:
            for k in [0, columns // 2]:
                if 2 * i in [0, rows] and 2 * k in [0, columns]:
                    spectrum[i, k] = complex(spectrum[i, k].real, 0.0)
        back = spectrum.copy()
        for j in range(half.shape[1]):
            back[:, j] = ifft(spectrum[:, j].copy())
        real = irfft2(spectrum, (rows, columns))
        whole = True
        for i in range(rows):
            line = irfft(back[i, :].copy(), columns)
            for j in range(columns):
                whole = whole and real[i, j] == line[j]
        print(
            rows, columns, same(fft2(x), by_lines(x)), same(ifftn(x), inverse_by_lines(x)),
            same(rfft2(image), spectrum), whole,
        )
";
    let printed = "\
1 1 True True True True
1 8 True True True True
4 1 True True True True
3 29 True True True True
32 6 True True True True
33 64 True True True True
64 33 True True True True
40 35 True True True True
31 77 True True True True
58 45 True True True True
";
    prints("fft-lines", program, printed).unwrap();
}
