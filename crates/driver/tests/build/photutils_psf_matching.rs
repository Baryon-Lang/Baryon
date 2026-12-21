//! Photutils-Baryon's PSF matching, `photutils.psf_matching` (roadmap 4.7.14), against the
//! results Photutils 3.1.1 recorded in `tests/fixtures/psf_matching/`, and its errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value, a result may stray from Photutils' where the C library is
/// not glibc, as Photutils' was when it recorded them: 1e-14, the bound the chief designer
/// approved for the platform's last-bit differences in its maths functions (2026-12-13). On
/// Linux it is 0, every bit. For the windows it is a fraction of their largest value, 1.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0"
    } else {
        "1e-14"
    }
}

/// The five windows, `make_kernel`, `make_wiener_kernel` and `resize_psf` give Photutils' values in
/// 130 recorded cases: windows of every kind and shape, kernels with every window and penalty, and
/// PSFs resized with every spline order. Resized PSFs have Photutils' bits, and windows on Linux
/// too, elsewhere within [`tolerance`]; kernels, whose Fourier transforms are Baryon's rather than
/// `SciPy`'s, agree to 1e-11 of their largest value.
#[test]
fn psf_matching_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/psf_matching/matching.byn");
    let directory = package("photutils-psf-matching", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/psf_matching");
    fs::copy(
        fixtures.join("matching.txt"),
        directory.join("matching.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Window parameters outside [0, 1], even, non-finite, zero-sum or unequal PSFs, a bad
/// regularization or penalty, PSFs smaller than the penalty, a bad pixel scale and a bad spline
/// order raise Photutils' `ValueError` messages.
#[test]
fn bad_psf_matching_arguments_raise_their_errors() -> io::Result<()> {
    prints(
        "photutils-psf-matching-errors",
        include_str!("../fixtures/psf_matching/errors.byn"),
        "alpha must be between 0.0 and 1.0, inclusive. Got: 1.5\n\
         beta must be between 0.0 and 1.0, inclusive. Got: -0.5\n\
         alpha must be between 0.0 and 1.0, inclusive. Got: 2.0\n\
         beta must be between 0.0 and 1.0, inclusive. Got: -1.0\n\
         source_psf must have odd dimensions, got shape (4, 5).\n\
         source_psf contains NaN or Inf values.\n\
         source_psf must have a nonzero sum. It cannot be normalized.\n\
         source_psf and target_psf must have the same shape (i.e., registered with the same \
         pixel scale).\n\
         regularization must be in the range [0, 1), got 1.0.\n\
         regularization must be a positive number.\n\
         Invalid penalty string 'x'. Must be \"laplacian\" or \"biharmonic\".\n\
         PSFs must be at least as large as the penalty operator. PSF shape is (3, 3), but \
         penalty shape is (5, 5).\n\
         input_pixel_scale and output_pixel_scale must be positive.\n\
         order must be an integer from 0 to 5\n\
         psf must have odd dimensions, got shape (2, 3).\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_psf_matching_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-psf-matching.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-psf-matching-page", program, shown)
}
