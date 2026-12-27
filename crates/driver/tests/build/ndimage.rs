//! `SciPy`'s image processing, the `ndimage` module (roadmap 3.22.1 and 3.22.4), against the
//! filters, morphology, measurements and interpolation `SciPy` 1.18.1 recorded in
//! `tests/fixtures/ndimage/`, and `SciPy`'s errors. The filters and splines are sums of products,
//! so every value is `SciPy`'s to the last bit everywhere; the Gaussian weights go through `exp`
//! and the spline filter through `pow`, which Baryon rounds correctly on every platform.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value, a result that went through `exp` or `pow` may stray from
/// `SciPy`'s: 0, every bit, on every platform, since Baryon's maths functions are correctly
/// rounded (roadmap 3.31.3).
const TOLERANCE: &str = "0";

/// Builds `program` as the package `name`, copies the recorded file `recorded` beside it, with
/// `tolerance.txt` holding [`TOLERANCE`], runs it there and returns what it printed.
///
/// # Errors
///
/// When writing the package, copying the file, or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build or does not exit with status 0.
fn printed(name: &str, program: &str, recorded: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ndimage");
    fs::copy(fixtures.join(recorded), directory.join(recorded))?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// A maximum or minimum filter of an image, which compares whole rows at once, gives the bits of
/// the same filter of each line alone, which keeps `SciPy`'s ring of candidates: 240 cases with
/// ties, zeros of both signs, a NaN and windows on both sides of the length that picks the way.
#[test]
fn images_and_lines_have_the_same_extremes() -> io::Result<()> {
    prints(
        "ndimage-extremes",
        include_str!("../fixtures/ndimage/extremes.byn"),
        "15504000 pixels compared, 0 differ\n",
    )
}

/// A mask dilated by runs of the structure is the one dilated by a look at each of its points (roadmap
/// 3.22.15): 3,000 random masks with even sides, origins, repeats and structures wider than the 255
/// columns that a byte counts.
#[test]
fn masks_grow_as_by_each_point_of_the_structure() -> io::Result<()> {
    prints(
        "ndimage-dilation",
        include_str!("../fixtures/ndimage/dilation.byn"),
        "404180 pixels compared, 0 differ\n",
    )
}

/// A rank filter of a line under a wide window gives the value of that rank in each window sorted
/// alone, with ties, NaN and lines shorter than the window (roadmap 3.22.6).
#[test]
fn wide_windows_give_the_rank_of_each_window() -> io::Result<()> {
    prints(
        "ndimage-wide-windows",
        include_str!("../fixtures/ndimage/wide_windows.byn"),
        "68724 values compared, 0 differ\n",
    )
}

/// The linear, rank and generic filters give `SciPy`'s values in 240 cases: lines and images
/// with NaN, infinite values and signed zeros, every boundary mode, random origins and
/// windows wider than the image.
#[test]
fn filters_match_scipy_to_the_bit() -> io::Result<()> {
    let program = include_str!("../fixtures/ndimage/filters.byn");
    assert_eq!(
        printed("ndimage-filters", program, "filters.txt")?,
        "done\n"
    );
    Ok(())
}

/// A one-dimensional filter works out a long line 4,096 values at a time, on every core, and takes
/// a few weights at once (roadmap 3.10.18): plain, symmetric and antisymmetric kernels of 1 to 12
/// weights, on lines on both sides of one and two stretches, give the bits of `SciPy`'s loop, one
/// value and one weight at a time.
#[test]
fn long_lines_are_filtered_as_short_ones_are() -> io::Result<()> {
    prints(
        "ndimage-long-lines",
        include_str!("../fixtures/ndimage/long_lines.byn"),
        "0 of 787992 values differ\n",
    )
}

/// Binary and grey dilation, labelling, `find_objects` and `sum_labels` give `SciPy`'s values
/// in 120 cases.
#[test]
fn morphology_and_measurements_match_scipy() -> io::Result<()> {
    let program = include_str!("../fixtures/ndimage/morphology.byn");
    assert_eq!(
        printed("ndimage-morphology", program, "morphology.txt")?,
        "done\n"
    );
    Ok(())
}

/// `label`, which takes a row's pixels a run at a time, gives the numbers of a labelling that
/// spreads from pixel to pixel, on 640 random masks of up to 13 by 13 pixels, empty ones
/// included, through each of the 16 symmetric structures (roadmap 3.22.5).
#[test]
fn labels_of_runs_are_those_of_pixels() {
    let program = include_str!("../fixtures/ndimage/label_runs.byn");
    prints(
        "ndimage-label-runs",
        program,
        "0 of 640 masks labelled otherwise, 3316 groups\n",
    )
    .unwrap();
}

/// The spline filter, `map_coordinates`, `zoom` and `affine_transform` give `SciPy`'s values in
/// 200 cases: every spline order and boundary mode, with and without `prefilter`.
#[test]
fn interpolation_matches_scipy_to_the_bit() -> io::Result<()> {
    let program = include_str!("../fixtures/ndimage/interpolation.byn");
    assert_eq!(
        printed("ndimage-interpolation", program, "interpolation.txt")?,
        "done\n"
    );
    Ok(())
}

/// `map_coordinates` at 1,200 points and `rotate`, which filter eight columns side by side and work
/// out a line of points at once (roadmap 3.22.17), give the bits of `SciPy` 1.18.1's values in
/// seven modes and five orders.
#[test]
fn many_points_and_turned_images_match_scipy() -> io::Result<()> {
    prints(
        "ndimage-resampled",
        include_str!("../fixtures/ndimage/resampled.byn"),
        include_str!("../fixtures/ndimage/resampled.txt"),
    )
}

/// The rank and edge filters, the morphology of masks and images, `shift`, `rotate`,
/// `center_of_mass` and `distance_transform_edt` give `SciPy`'s values in 400 cases, 20 of each
/// function. Those `SciPy` works out through BLAS may differ in the last digits, as
/// `everyday.byn` says.
#[test]
fn everyday_functions_match_scipy() -> io::Result<()> {
    let program = include_str!("../fixtures/ndimage/everyday.byn");
    assert_eq!(
        printed("ndimage-everyday", program, "everyday.txt")?,
        "done\n"
    );
    Ok(())
}

/// Bad arguments raise `SciPy`'s errors with its messages, and a small labelling reads as
/// `SciPy`'s.
#[test]
fn bad_arguments_raise_scipys_errors() {
    let program = include_str!("../fixtures/ndimage/errors.byn");
    prints(
        "ndimage-errors",
        program,
        "boundary mode not supported\n\
         Invalid origin; origin must satisfy -(len(weights) // 2) <= origin <= \
         (len(weights)-1) // 2\n\
         no filter weights given\n\
         axis 2 is out of bounds for array of dimension 2\n\
         Invalid origin; origin must satisfy -(weights.shape[k] // 2) <= origin[k] <= \
         (weights.shape[k]-1) // 2\n\
         Radius must be a nonnegative integer.\n\
         order must be non-negative\n\
         incorrect filter size\n\
         invalid origin\n\
         All-zero footprint is not supported.\n\
         negative dimensions are not allowed\n\
         structure must not be empty\n\
         mask and input must have equal sizes\n\
         spline order not supported\n\
         invalid shape for coordinate array\n\
         spline order not supported\n\
         Expected homogeneous transformation matrix with shape (3, 3) for image shape (2, 2), \
         but bottom row was not equal to [0, 0, 1]\n\
         affine matrix has wrong number of rows\n\
         rank not within filter footprint size\n\
         invalid percentile\n\
         invalid rotation plane specified\n\
         [[1 0 2]\n [0 0 2]] 2\n\
         0 1 0 1\n\
         [1. 5. 0.]\n",
    )
    .unwrap();
}

/// The rank filters of images give the value that sorting each window finds: over the edges of the
/// blocks an image is cut in, in every boundary mode, under a box of few points, whose windows are
/// sorted, and a line and a footprint with holes, whose windows slide, with NaN, infinities and
/// many equal numbers (roadmap 3.22.14).
#[test]
fn sliding_windows_give_what_sorting_each_window_does() -> io::Result<()> {
    let program = r#"from math import inf, isnan, nan
from ndimage import median_filter, percentile_filter, rank_filter


def reads(index: int, length: int, mode: str) -> int:
    if index >= 0 and index < length:
        return index
    if mode == "constant":
        return -1
    if mode == "nearest":
        return min(max(index, 0), length - 1)
    if mode == "wrap":
        return index % length
    turn = index % (2 * length)
    return turn if turn < length else 2 * length - 1 - turn


def sorted_windows(
    image: Array[f64, 2], box: Array[bool, 2], rank: int, mode: str
) -> Array[f64, 2]:
    rows, columns = image.shape
    height, width = box.shape
    out: Array[f64, 2] = Array.zeros((rows, columns))
    for i in range(rows):
        for j in range(columns):
            window: list[f64] = []
            for a in range(height):
                for b in range(width):
                    if box[a, b]:
                        row = reads(i + a - height // 2, rows, mode)
                        column = reads(j + b - width // 2, columns, mode)
                        window.append(7.0 if row < 0 or column < 0 else image[row, column])
            numbers = [value for value in window if not isnan(value)]
            numbers.sort()
            out[i, j] = numbers[rank] if rank < len(numbers) else nan
    return out


def differing(found: Array[f64, 2], wanted: Array[f64, 2]) -> int:
    count = 0
    for i in range(found.shape[0]):
        for j in range(found.shape[1]):
            same = found[i, j] == wanted[i, j] or (isnan(found[i, j]) and isnan(wanted[i, j]))
            count += 0 if same else 1
    return count


def main() -> Raises[None, ValueError | RuntimeError]:
    holes: Array[bool, 2] = Array.fill((5, 4), True)
    holes[0, 0] = False
    holes[2, 1] = False
    line: Array[bool, 2] = Array.fill((1, 70), True)
    for shape in [(70, 131), (3, 5), (129, 2)]:
        image: Array[f64, 2] = Array.zeros(shape)
        for i in range(shape[0]):
            for j in range(shape[1]):
                mixed = (i * 7919 + j * 104729) % 10007
                image[i, j] = f64(mixed % 40 if j % 3 == 0 else mixed)
                if mixed % 17 < 3:
                    image[i, j] = [nan, inf, -inf][mixed % 17]
        wrong = 0
        for mode in ["reflect", "nearest", "constant", "wrap"]:
            square: Array[bool, 2] = Array.fill((3, 3), True)
            wrong += differing(
                median_filter(image, 3, mode=mode, cval=7.0), sorted_windows(image, square, 4, mode)
            )
            wrong += differing(
                rank_filter(image, 7, 3, mode=mode, cval=7.0),
                sorted_windows(image, square, 7, mode),
            )
            wrong += differing(
                rank_filter(image, 5, footprint=holes, mode=mode, cval=7.0),
                sorted_windows(image, holes, 5, mode),
            )
            wrong += differing(
                percentile_filter(image, 30.0, footprint=line, mode=mode, cval=7.0),
                sorted_windows(image, line, 21, mode),
            )
        print(shape, wrong)
"#;
    prints(
        "ndimage-sliding-windows",
        program,
        "(70, 131) 0\n(3, 5) 0\n(129, 2) 0\n",
    )
}
