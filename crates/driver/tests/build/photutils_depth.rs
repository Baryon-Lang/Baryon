//! Photutils-Baryon's `ImageDepth` and `make_random_cmap`, in `photutils.utils` (roadmap
//! 4.7.14), against the results Photutils 3.1.1 recorded in `tests/fixtures/depth/` from the
//! same random draws, and their errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value, a result may stray from Photutils' where the C library is
/// not glibc, as Photutils' was when it recorded them: 1e-14, the bound the chief designer
/// approved for the platform's last-bit differences in its maths functions (2026-12-13). On
/// Linux it is 0, every bit.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0"
    } else {
        "1e-14"
    }
}

/// `ImageDepth` and `make_random_cmap` give Photutils' values, on Linux to the last bit and
/// elsewhere to [`tolerance`], in 56 cases recorded by running Photutils with Baryon's `Philox`
/// draws in place of `NumPy`'s: colour tables, and depths with and without masks, padding,
/// overlapping or separated apertures and every kind of clipping.
#[test]
fn depths_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/depth/depth.byn");
    let directory = package("photutils-depth", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/depth");
    fs::copy(fixtures.join("depth.txt"), directory.join("depth.txt"))?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A radius not above 0, a negative padding, no apertures or iterations, an image with no room
/// for an aperture, more apertures than room and no colours raise Photutils' `ValueError`
/// messages.
#[test]
fn bad_depth_arguments_raise_their_errors() -> io::Result<()> {
    prints(
        "photutils-depth-errors",
        include_str!("../fixtures/depth/errors.byn"),
        "aper_radius must be > 0\n\
         mask_pad must be >= 0\n\
         n_apertures must be >= 1\n\
         n_iters must be >= 1\n\
         There are no unmasked pixel values (including the masked image borders).\n\
         Too many apertures for given unmasked area\n\
         n_colors must be at least 1\n",
    )
}

/// A clipper that grows leaves out the fluxes beside a clipped one and measures the rest, where
/// Photutils 3.1.1 gives NaN for both limits (roadmap 4.7.27).
#[test]
fn a_clipper_that_grows_measures_the_fluxes_it_keeps() -> io::Result<()> {
    prints(
        "photutils-depth-grown",
        "\
from astrobaryon.stats import SigmaClip
from photutils.utils import ImageDepth


def main() -> Raises[None, ValueError]:
    data: Array[f64, 2] = Array.zeros((60, 60))
    for i in range(60):
        for j in range(60):
            data[i, j] = float((7 * i + 11 * j * j) % 13)
    data[30, 30] = 5000.0
    limits: list[f64] = []
    for grow in [0.0, 1.0]:
        clip = SigmaClip(sigma=2.0, maxiters=2, grow=grow)
        depth = ImageDepth(3.0, clip, n_apertures=100, n_iters=2, seed=3)
        limits.append(depth(data, None)[0])
    print(limits[1] > 0.0, limits[1] < limits[0])
",
        "True True\n",
    )
}
