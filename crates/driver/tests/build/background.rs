//! Photutils-Baryon's background estimation, `photutils.background` (roadmap 4.7.3), against the
//! `Background2D` results Photutils 3.2.0 recorded in `tests/fixtures/background/`, and Photutils'
//! errors. Each box's statistics, the mesh filling, filtering and resampling take Photutils' steps
//! in its order, so every value is Photutils' to the last bit, or within 1e-14 where a box is
//! filled from others that are equally near, which each case's `ties` says; the spline filter under
//! the resampling goes through `pow`, which Baryon rounds correctly on every platform.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value, a result that went through `pow` may stray from Photutils': 0,
/// every bit, on every platform, since Baryon's maths functions are correctly rounded (roadmap
/// 3.31.3).
const TOLERANCE: &str = "0";

/// `Background2D` gives Photutils' meshes, counts, medians and maps in 120 cases: random images
/// with gradients, stars, NaN and infinite pixels, masks and coverage masks, every background
/// and RMS estimator, clipper, filter size and threshold, and the boxes Photutils refuses.
#[test]
fn background2d_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/background/background.byn");
    let directory = package("photutils-background", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/background");
    fs::copy(
        fixtures.join("background.txt"),
        directory.join("background.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// `LocalBackground` gives Photutils' background in 150 cases: rings of random radii about
/// random positions on, at the edge of and off random images with NaN and infinite pixels and
/// masks, every estimator with its own clipper, and the errors Photutils raises. The ring's
/// statistics take only sums, products and square roots, so they are Photutils' to the last
/// bit on every system.
#[test]
fn local_background_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/background/local.byn");
    let directory = package("photutils-local-background", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/background");
    fs::copy(fixtures.join("local.txt"), directory.join("local.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// The background estimators called on their own give Photutils' estimates in 200 cases: lines and
/// images with NaN and infinite values, every estimator with Photutils' default clipper, none or a
/// random one. The biweight scale raises weights to the fourth power through `pow`, so it is
/// checked to `TOLERANCE`.
#[test]
fn estimators_on_their_own_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/background/calc.byn");
    let directory = package("photutils-estimators", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/background");
    fs::copy(fixtures.join("calc.txt"), directory.join("calc.txt"))?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Bad arguments raise Photutils' errors with its messages, and a box larger than the image
/// is cut to it.
#[test]
fn bad_arguments_raise_photutils_errors() {
    let program = "\
from math import nan
from photutils.background import Background2D


def tried(data: Array[f64, 2], box: tuple[int, int], size: tuple[int, int], exclude: f64) -> None:
    try:
        Background2D(data, box, filter_size=size, exclude_percentile=exclude)
        print(\"ok\")
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, ValueError]:
    data: Array[f64, 2] = Array.zeros((20, 20)) + 1.0
    data[0, 0] = 5.0
    tried(Array.zeros((20, 20)) + nan, (5, 5), (3, 3), 10.0)
    tried(data, (0, 5), (3, 3), 10.0)
    tried(data, (5, -1), (3, 3), 10.0)
    tried(data, (5, 5), (3, 3), 101.0)
    tried(data, (5, 5), (0, 3), 10.0)
    tried(data, (5, 5), (4, 3), 10.0)
    try:
        Background2D(data, 5, mask=Array.zeros((3, 3)) != 0.0)
    except ValueError as error:
        print(error.message)
    try:
        Background2D(data, 5, coverage_mask=Array.zeros((3, 3)) != 0.0)
    except ValueError as error:
        print(error.message)
    try:
        Background2D(data, 5, mask=Array.zeros((20, 20)) == 0.0)
    except ValueError as error:
        print(error.message)
    bkg = Background2D(data, (7, 30), filter_size=(1, 1), exclude_percentile=100.0)
    print(bkg.box_size, bkg.background_mesh.shape[0], bkg.background_mesh.shape[1])
    print(bkg.n_pixels_map[19, 19])
";
    prints(
        "photutils-background-errors",
        program,
        "Input data contains all nonfinite (NaN or infinity) values. Cannot compute a background.\n\
         box_size must be > 0\n\
         box_size must be > 0\n\
         exclude_percentile must be between 0 and 100 (inclusive)\n\
         filter_size must have an odd value for both axes\n\
         filter_size must have an odd value for both axes\n\
         data and mask must have the same shape\n\
         data and coverage_mask must have the same shape\n\
         All input pixels are masked. Cannot compute a background.\n\
         (7, 20) 3 1\n\
         120\n",
    )
    .unwrap();
}

/// The worked example `docs/examples/sky_map.byn` prints what its twin in Photutils printed.
#[test]
fn sky_map_example_prints_photutils_numbers() {
    prints(
        "example-sky-map",
        include_str!("../../../../docs/examples/sky_map.byn"),
        "mesh: 6 by 8 boxes\n\
         median background 121.9892, rms 3.6229\n\
         pixel (0, 0): background 106.0250, sky 100.0000\n\
         pixel (30, 40): background 122.5184, sky 122.0000\n\
         pixel (59, 79): background 139.1320, sky 143.4000\n\
         272 pixels 5 sigma above the background\n",
    )
    .unwrap();
}

/// A median filter wider than the mesh covers it whole from every box, as Photutils' does, and
/// costs no more than the mesh: `filter_size` of a billion boxes gives what Photutils 3.1.1 gives
/// for 1001, which it can still allocate (roadmap 1.9.1077, issue #1480). Before, it panicked
/// out of memory building the footprint.
#[test]
fn a_filter_wider_than_the_mesh_gives_photutils_result() -> io::Result<()> {
    let program = "\
from photutils.background import Background2D


def main() -> Raises[None, ValueError]:
    data = Array.arange(64.0).reshape((8, 8)).copy()
    data[3, 5] = 200.0
    for size in [(7, 7), (1000000001, 1000000001), (1000000001, 3)]:
        mesh = Background2D(data, (2, 2), filter_size=size).background_mesh
        print(mesh[0, 0], mesh[0, 1], mesh[0, 2], mesh[0, 3], mesh[3, 3])
";
    prints(
        "background-wide-filter",
        program,
        "31.5 31.5 31.5 31.5 31.5\n31.5 31.5 31.5 31.5 31.5\n29.5 30.5 32.5 33.5 33.5\n",
    )
}

/// A biweight location with its own centre, in a ring on the image and in one off it.
const EMPTY_RING: &str = "\
from photutils.background import BiweightLocationBackground, LocalBackground


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((20, 20)) + 7.0
    estimator = BiweightLocationBackground(c=9.0, M=11.0, sigma_clip=None)
    ring = LocalBackground(1.0, 2.0, estimator)
    print(ring(image, Array([5.0, -50.0]), Array([5.0, -50.0])))
";

/// A ring with no pixels has a background of NaN whatever the estimator, as Photutils' has with
/// `AstroPy` 8.0.3; a biweight location given its centre `M` gave `M`, as `AstroPy` 8.0.2 did
/// (roadmap 1.9.2000, issue #1857).
#[test]
fn a_ring_with_no_pixels_has_no_background() -> io::Result<()> {
    prints("photutils-empty-ring", EMPTY_RING, "[11. nan]\n")
}

/// Builds `program` as the package `name`, runs it beside the recorded file `recorded` and
/// [`TOLERANCE`], and checks that it finds no difference.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn agrees(name: &str, program: &str, recorded: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/background");
    fs::copy(fixtures.join(recorded), directory.join(recorded))?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Every background and RMS estimator along an axis of an image, or of a line, gives Photutils'
/// array in 240 cases, with NaN and infinite values, any clipper or none, and both signs of
/// `axis` (roadmap 4.7.27).
#[test]
fn estimators_along_an_axis_match_photutils() -> io::Result<()> {
    agrees(
        "photutils-estimators-axis",
        include_str!("../fixtures/background/axis.byn"),
        "axis.txt",
    )
}

/// `Background2D`, `LocalBackground` and `ApertureStats` with a clipper that grows give
/// Photutils' values in 80 cases, boxes cut by the image's edges included (roadmap 4.7.27).
#[test]
fn clippers_that_grow_match_photutils() -> io::Result<()> {
    agrees(
        "photutils-background-grown",
        include_str!("../fixtures/background/grown.byn"),
        "grown.txt",
    )
}

/// One number for `filter_size` is both of its axes, lists of positions are arrays of them, and
/// an even filter, an axis the data does not have and lists of two lengths raise `NumPy`'s and
/// Photutils' messages.
#[test]
fn short_forms_agree_and_bad_axes_raise() -> io::Result<()> {
    let program = "\
from photutils.background import Background2D, LocalBackground, MedianBackground, StdBackgroundRMS


def main() -> Raises[None, ValueError]:
    data: Array[f64, 2] = Array.zeros((24, 24))
    for i in range(24):
        for j in range(24):
            data[i, j] = 10.0 + float((7 * i + 5 * j * j) % 11)
    one = Background2D(data, 6, filter_size=3)
    two = Background2D(data, (6, 6), filter_size=(3, 3))
    print(one.background[3, 17] == two.background[3, 17], one.background_median)
    local = LocalBackground(2.0, 5.0)
    print(local(data, [5.0, 90.0], [7.0, 7.0]))
    print(local.to_aperture([5.0, 9.0], [7.0, 8.0]).positions[1, 1])
    try:
        Background2D(data, 6, filter_size=2)
    except ValueError as error:
        print(error.message)
    try:
        MedianBackground()(data, axis=2)
    except ValueError as error:
        print(error.message)
    try:
        StdBackgroundRMS()(Array([1.0, 2.0]), axis=1)
    except ValueError as error:
        print(error.message)
    try:
        local(data, [5.0], [7.0, 7.0])
    except ValueError as error:
        print(error.message)
";
    prints(
        "photutils-background-forms",
        program,
        "True 14.65625\n\
         [15. nan]\n\
         8.0\n\
         filter_size must have an odd value for both axes\n\
         axis 2 is out of bounds for array of dimension 2\n\
         axis 1 is out of bounds for array of dimension 1\n\
         x and y must have the same shape\n",
    )
}

/// `plot_meshes` marks the centres Photutils marks, `x` of 2.5 and 8.5 and `y` of 1.5, 5.5 and
/// 9.5: the box the mask covers and the column cut by the image's edge, which are filled from
/// their neighbours, get no marker and no outline.
#[test]
fn plot_meshes_marks_the_measured_boxes() -> io::Result<()> {
    let program = "\
import byplot as plt
from photutils.background import Background2D


def main() -> Raises[None, OSError | ValueError]:
    data: Array[f64, 2] = Array.zeros((12, 17))
    mask: Array[bool, 2] = Array.zeros((12, 17), bool)
    for i in range(12):
        for j in range(17):
            data[i, j] = 10.0 + float((7 * i + 3 * j) % 5)
            mask[i, j] = 4 <= i < 8 and 6 <= j < 12
    background = Background2D(data, (4, 6), mask=mask, filter_size=3)
    marked = plt.axes()
    background.plot_meshes(marked)
    marked.savefig(\"marked.svg\")
    outlined = plt.axes()
    background.plot_meshes(outlined, color=\"r\", outlines=True, lw=2.0)
    outlined.savefig(\"outlined.svg\")
";
    let directory = package("photutils-background-meshes", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let marked = fs::read_to_string(directory.join("marked.svg"))?;
    let outlined = fs::read_to_string(directory.join("outlined.svg"))?;
    assert_eq!(marked.matches("<use href=\"#marker1\"").count(), 5);
    assert!(!marked.contains("stroke-width=\"2.0\""));
    let centres = [
        (154.996, 255.168),
        (317.324, 255.168),
        (154.996, 174.528),
        (154.996, 93.888),
        (317.324, 93.888),
    ]
    .iter()
    .map(|(x, y)| format!("<use href=\"#marker1\" x=\"{x:.3}\" y=\"{y:.3}\"/>"))
    .collect::<Vec<_>>()
    .concat();
    assert!(outlined.contains(&centres), "{outlined}");
    let edge = "stroke=\"#ff0000\" stroke-width=\"2.0\"";
    assert_eq!(outlined.matches(edge).count(), 5);
    Ok(())
}

/// `make_morans_i_map` and `make_morans_i_mask` give Photutils' maps, masks, warnings and errors to
/// the last bit in 30 cases: narrow and wide images, one of more than a million pixels, patches of
/// 5 to 41, pixels left out, equal and extreme values, weights and an `NDData`.
#[test]
fn source_masks_by_morans_i_match_photutils() -> io::Result<()> {
    prints(
        "photutils-morans",
        include_str!("../fixtures/background/morans.byn"),
        include_str!("../fixtures/background/morans.txt"),
    )
}

/// The page's example of a source mask made before the sky is known prints what Photutils does.
#[test]
fn a_source_mask_before_the_sky_is_known() -> io::Result<()> {
    prints(
        "photutils-morans-example",
        "\
from photutils.background import Background2D, make_morans_i_map, make_morans_i_mask
from photutils.datasets import make_100gaussians_image


def main() -> Raises[None, ValueError | RuntimeError]:
    image = make_100gaussians_image()
    alike = make_morans_i_map(image)
    print(f\"{alike[42, 330]:.2f} {alike[205, 345]:.2f}\")
    sources = make_morans_i_mask(image)
    print(f\"{100.0 * sources.mean():.1f} percent of the pixels are sources\")
    plain = Background2D(image, (50, 50))
    masked = Background2D(image, (50, 50), mask=sources, exclude_percentile=50.0)
    print(f\"{plain.background_median:.3f} {masked.background_median:.3f}\")
",
        "-0.00 0.41\n38.5 percent of the pixels are sources\n5.097 4.981\n",
    )
}

/// The median of a box is that of its sorted pixels, for boxes of up to 100 pixels, which merges
/// sort, and larger ones, which `Array.sort` does, with a `-0.0` and pixels that are the same
/// (roadmap 4.7.105).
#[test]
fn boxes_of_every_size_are_sorted() -> io::Result<()> {
    let program = r"import random
from stats import median
from photutils.background import Background2D, MedianBackground


def main() -> Raises[None, ValueError]:
    rng = random.default_rng(5)
    image = rng.normal(100.0, 5.0, size=(66, 66))
    image[3, 4] = -0.0
    image[60:, 60:] = 7.0
    for side in [1, 3, 10, 11, 33]:
        found = Background2D(
            image, side, sigma_clip=None, filter_size=(1, 1), bkg_estimator=MedianBackground(),
        ).background_mesh
        same = True
        for i in range(66 // side):
            for j in range(66 // side):
                box = image[i * side : (i + 1) * side, j * side : (j + 1) * side].copy()
                same = same and found[i, j] == median(box)
        print(side, same)
";
    prints(
        "photutils-box-sizes",
        program,
        "1 True\n3 True\n10 True\n11 True\n33 True\n",
    )
}
