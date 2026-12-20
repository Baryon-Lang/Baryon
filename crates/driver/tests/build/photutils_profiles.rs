//! Photutils-Baryon's radial profiles and curves of growth, `photutils.profiles` (roadmap
//! 4.7.14), against the results Photutils 3.1.1 recorded in `tests/fixtures/profiles/`, and
//! their errors.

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

/// `RadialProfile`, `CurveOfGrowth`, `EllipticalCurveOfGrowth` and `EnsquaredCurveOfGrowth` give
/// Photutils' values in 140 recorded cases: sources on and off the image, non-finite pixels, error
/// images, masks, every method, both normalizations, and the curves read at sizes and enclosed
/// fluxes. Every value has Photutils' bits on Linux and is within [`tolerance`] elsewhere, but the
/// sizes found from an enclosed flux, which `SciPy` finds through LAPACK, to 1e-12 relative.
#[test]
fn profiles_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/profiles/profiles.byn");
    let directory = package("photutils-profiles", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/profiles");
    fs::copy(
        fixtures.join("profiles.txt"),
        directory.join("profiles.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A bad method or subpixel count, an error or mask of another shape, too few, negative, zero
/// or unordered sizes, a centre that is not finite, a bad axis ratio, a bad normalization and a
/// curve with too few finite values raise Photutils' `ValueError` messages.
#[test]
fn bad_profile_arguments_raise_their_errors() -> io::Result<()> {
    prints(
        "photutils-profiles-errors",
        include_str!("../fixtures/profiles/errors.byn"),
        "Invalid method: 'foo'\n\
         subpixels must be a strictly positive integer\n\
         error must have the same shape as data\n\
         radii must be a 1D array and have at least two values\n\
         minimum radii must be >= 0\n\
         radii must be strictly increasing\n\
         mask must have the same shape as data\n\
         'positions' must not contain any nonfinite (e.g., NaN or inf) positions\n\
         radii must be > 0\n\
         half_sizes must be > 0\n\
         axis_ratio must be in the range 0 < axis_ratio <= 1\n\
         half_sizes must be strictly increasing\n\
         invalid method, must be 'max' or 'sum'\n\
         The curve-of-growth profile must have at least two finite values to be interpolated.\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_profiles_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-profiles.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-profiles-page", program, shown)
}
