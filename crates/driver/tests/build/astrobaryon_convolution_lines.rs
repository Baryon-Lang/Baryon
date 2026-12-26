//! `convolve` of long lines and of images against its definition (roadmap 4.7.22). It adds several
//! weights to a whole row at a time, on every core, and cuts a long line into pieces; every value
//! must keep the bits of the plain sum, one weight after another. `interpolate_replace_nans`, which
//! works out only the missing pixels, against `convolve` (roadmap 4.2.9.16).

use super::examples::prints;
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

/// Images and lines with few and with many missing values, an infinite one, a kernel with negative
/// weights and a missing `fill_value`, for each boundary: every missing value becomes what
/// `convolve` gives there, and every other stays as it is.
#[test]
fn filled_gaps_are_what_convolve_gives_there() {
    let program = r#"import warnings
from astrobaryon.convolution import KernelSizeError, convolve, interpolate_replace_nans
from math import inf, isnan, nan
from random import Philox


def differing(data: Array[f64, 2], found: Array[f64, 2], smooth: Array[f64, 2]) -> int:
    wrong = 0
    for i in range(data.shape[0]):
        for j in range(data.shape[1]):
            expected = smooth[i, j] if isnan(data[i, j]) else data[i, j]
            same = found[i, j] == expected or (isnan(found[i, j]) and isnan(expected))
            wrong += 0 if same else 1
    return wrong


def main() -> Raises[None, ValueError | KernelSizeError | IndexError]:
    warnings.simplefilter("ignore")
    draws = Philox(42916)
    wrong = 0
    filled = 0
    for share in [0.004, 0.05, 0.4]:
        for kind in range(4):
            data = Array.zeros((60, 70))
            for i in range(60):
                for j in range(70):
                    data[i, j] = nan if draws.uniform() < share else draws.uniform() + 0.25
            data[0, 0] = nan
            data[59, 40] = nan
            if kind == 1:
                data[30, 30] = inf
                data[31, 32] = nan
            if kind == 2:
                data[10:18, 10:20] = nan
            kernel = Array.zeros((5, 7))
            for i in range(5):
                for j in range(7):
                    kernel[i, j] = draws.uniform() - (0.1 if kind == 3 else 0.0)
            for boundary in ["fill", "extend", "wrap", "none"]:
                side: str | None = None if boundary == "none" else boundary.copy()
                for outside in [0.0, 2.5, nan]:
                    found = interpolate_replace_nans(data, kernel, side, outside)
                    wrong += differing(data, found, convolve(data, kernel, side, outside))
                    line = data[59, :].copy()
                    weights = kernel[2, :].copy()
                    row = interpolate_replace_nans(line, weights, side, outside)
                    smooth = convolve(line, weights, side, outside)
                    wrong += differing(
                        line.reshape(1, 70), row.reshape(1, 70), smooth.reshape(1, 70),
                    )
                    filled += 1
    print(filled, wrong)
"#;
    prints("convolution-filled-gaps", program, "144 0\n").unwrap();
}

/// A missing value with none within the kernel's reach stays missing, with `AstroPy`'s warning, and
/// a kernel or boundary that `convolve` refuses is refused as soon as a value is missing.
#[test]
fn gaps_wider_than_the_kernel_stay_with_astropys_warning() {
    let program = r#"from astrobaryon.convolution import KernelSizeError, interpolate_replace_nans
from math import nan


def main() -> Raises[None, ValueError | KernelSizeError | IndexError]:
    line = Array.fill(40, 2.0)
    print(interpolate_replace_nans(line, Array([1.0, 1.0]), "extend")[0])
    line[7:10] = nan
    print(interpolate_replace_nans(line, Array([1.0, 1.0, 1.0]))[6:11])
    try:
        interpolate_replace_nans(line, Array([1.0, 1.0]))
    except KernelSizeError as error:
        print(error)
    try:
        interpolate_replace_nans(line, Array([1.0, -1.0, 0.0]))
    except ValueError as error:
        print(error)
"#;
    let expected = "2.0\n[ 2.  2. nan  2.  2.]\nKernel size must be odd in all axes.\n\
                    Setting nan_treatment='interpolate' requires the kernel to be normalized, \
                    but the input kernel has a sum close to zero. For a zero-sum kernel and data \
                    with NaNs, set nan_treatment='fill'.\n";
    let warning = "AstropyUserWarning: nan_treatment='interpolate', however, NaN values detected \
                   post convolution. A contiguous region of NaN values, larger than the kernel \
                   size, are present in the input array. Increase the kernel size to avoid this.\n";
    prints_and_warns("convolution-wide-gaps", program, expected, warning).unwrap();
    // The sum of three of these weights overflows beside the gap, not in it.
    let program = r#"from astrobaryon.convolution import KernelSizeError, interpolate_replace_nans
from math import nan


def main() -> Raises[None, ValueError | KernelSizeError | IndexError]:
    line = Array.fill(40, 1.0)
    line[7] = nan
    print(interpolate_replace_nans(line, Array.fill(3, 6e307))[6:9])
"#;
    prints_and_warns(
        "convolution-large-weights",
        program,
        "[1. 1. 1.]\n",
        warning,
    )
    .unwrap();
}
