//! `convolve` of long lines and of images against its definition (roadmap 4.7.22). It adds several
//! weights to a whole row at a time, on every core, and cuts a long line into pieces; every value
//! must keep the bits of the plain sum, one weight after another.

use super::library_warnings::prints_and_warns;

/// A line as long as a piece, one longer, of three pieces and far shorter than its kernel, and an
/// image, convolved with kernels of one weight, of a few and of more than a piece, for each
/// boundary, without NaN, with a few and, in the image, with many: every value
/// equals the sum of its products in the kernel's order. In the program, `total` is
/// the kernel's sum, or NaN when the data holds a NaN.
#[test]
fn convolutions_are_the_plain_sums_to_the_bit() {
    let program = r#"from astrobaryon.convolution import KernelSizeError, convolve
from math import isnan, nan
from random import Philox


def outside(at: int, n: int, boundary: str) -> int:
    if at >= 0 and at < n:
        return at
    if boundary == "wrap":
        return at % n
    if boundary == "extend":
        return 0 if at < 0 else n - 1
    return -1


def plain(
    data: Array[f64, 2], kernel: Array[f64, 2], total: f64, boundary: str, i: int, j: int,
) -> f64:
    height = kernel.shape[0]
    width = kernel.shape[1]
    top = 0.0
    bottom = 0.0
    for ii in range(height):
        row = outside(i - height // 2 + ii, data.shape[0], boundary)
        for jj in range(width):
            column = outside(j - width // 2 + jj, data.shape[1], boundary)
            value = data[row, column] if row >= 0 and column >= 0 else 0.0
            weight = kernel[height - 1 - ii, width - 1 - jj]
            if not isnan(value):
                top += value * weight
                bottom += weight
    if not isnan(total):
        return top / total
    return nan if bottom == 0.0 else top / bottom


def drawn(draws: InOut[Philox], rows: int, columns: int) -> Array[f64, 2]:
    out = Array.zeros((rows, columns))
    for i in range(rows):
        for j in range(columns):
            out[i, j] = draws.uniform() + 0.25
    return out


def same(a: f64, b: f64) -> bool:
    return a == b or (isnan(a) and isnan(b))


def main() -> Raises[None, ValueError | KernelSizeError | IndexError]:
    draws = Philox(4722)
    wrong = 0
    checked = 0
    for n, width in [(4096, 3), (4097, 9), (9000, 1), (9000, 6), (5, 21), (4500, 4101)]:
        kernel = drawn(draws, 1, width // 2 * 2 + 1)
        line = drawn(draws, 1, n)
        for holes in [False, True]:
            if holes:
                line[0, n // 2] = nan
            total = nan if holes else kernel.sum()
            for boundary in ["fill", "extend", "wrap"]:
                found = convolve(line[0, :].copy(), kernel[0, :].copy(), boundary=boundary)
                step = 1 if width < 100 else 499
                for j in range(0, n, step):
                    checked += 1
                    if not same(found[j], plain(line, kernel, total, boundary, 0, j)):
                        wrong += 1
    image = drawn(draws, 37, 41)
    kernel = drawn(draws, 5, 7)
    for missing in [0, 1, 2]:
        if missing == 1:
            image[0, 3] = nan
            image[20, 20] = nan
        if missing == 2:
            for i in range(37):
                image[i, 11] = nan
                image[i, (i * 5) % 41] = nan
        total = nan if missing > 0 else kernel.sum()
        for boundary in ["fill", "extend", "wrap"]:
            picture = convolve(image, kernel, boundary=boundary)
            for i in range(37):
                for j in range(41):
                    checked += 1
                    if not same(picture[i, j], plain(image, kernel, total, boundary, i, j)):
                        wrong += 1
        inner = convolve(image, kernel, boundary=None)
        for i in range(37):
            for j in range(41):
                checked += 1
                away = i >= 2 and i < 35 and j >= 3 and j < 38
                expected = plain(image, kernel, total, "fill", i, j) if away else 0.0
                if not same(inner[i, j], expected):
                    wrong += 1
    print(checked, wrong)
"#;
    let warning = "AstropyUserWarning: nan_treatment='interpolate', however, NaN values detected \
                   post convolution. A contiguous region of NaN values, larger than the kernel \
                   size, are present in the input array. Increase the kernel size to avoid this.\n";
    prints_and_warns("convolution-plain-sums", program, "175452 0\n", warning).unwrap();
}
