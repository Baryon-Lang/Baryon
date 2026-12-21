//! Photutils-Baryon's background estimation, `photutils.background` (roadmap 4.7.3), against
//! the `Background2D` results Photutils 3.1.1 recorded in `tests/fixtures/background/`, and
//! Photutils' errors. Each box's statistics, the mesh filling, filtering and resampling take
//! Photutils' steps in its order, so every value is Photutils' to the last bit, except where
//! equally near boxes tie in the filling, which `background.byn` checks more loosely as each
//! case's `ties` says; the spline filter under the resampling goes through the C library's
//! `pow`, so the maps are Photutils' to the last bit where the C library is glibc.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value, a result that went through the C library's `pow` may stray
/// from Photutils' where the C library is not glibc, as `NumPy`'s was when Photutils recorded
/// it: 1e-14, the bound the chief designer approved for the platform's last-bit differences in
/// its maths functions (2026-12-13). On Linux it is 0, every bit.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0"
    } else {
        "1e-14"
    }
}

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
    fs::write(directory.join("tolerance.txt"), tolerance())?;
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

/// The background estimators called on their own give Photutils' estimates in 200 cases: lines
/// and images with NaN and infinite values, every estimator with Photutils' default clipper,
/// none or a random one. The biweight scale raises weights to the fourth power through the C
/// library's `pow`, so elsewhere than Linux it may stray by `tolerance()`.
#[test]
fn estimators_on_their_own_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/background/calc.byn");
    let directory = package("photutils-estimators", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/background");
    fs::copy(fixtures.join("calc.txt"), directory.join("calc.txt"))?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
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
