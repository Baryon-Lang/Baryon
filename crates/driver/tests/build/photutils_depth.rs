//! Photutils-Baryon's `ImageDepth` and `make_random_cmap`, in `photutils.utils` (roadmap
//! 4.7.14), against the results Photutils 3.1.1 recorded in `tests/fixtures/depth/` from the
//! same random draws, and their errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value, a result may stray from Photutils': 0, every bit, on every
/// platform, since Baryon's maths functions are correctly rounded (roadmap 3.31.3).
const TOLERANCE: &str = "0";

/// `ImageDepth` and `make_random_cmap` give Photutils' values, to [`TOLERANCE`], in 56 cases
/// recorded by running Photutils with Baryon's `Philox` draws in place of `NumPy`'s: colour
/// tables, and depths with and without masks, padding, overlapping or separated apertures and
/// every kind of clipping.
#[test]
fn depths_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/depth/depth.byn");
    let directory = package("photutils-depth", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/depth");
    fs::copy(fixtures.join("depth.txt"), directory.join("depth.txt"))?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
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
