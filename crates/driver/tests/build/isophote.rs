//! Photutils-Baryon's isophotes, `photutils.isophote` (roadmap 4.7.13), against the samples,
//! harmonic fits and image fits Photutils 3.1.1 recorded in `tests/fixtures/isophote/`, and the
//! module's errors. The samples are the C library's sines and cosines in Photutils' order, and the
//! harmonic fits are MINPACK's `lmdif` with `leastsq`'s covariance in the order of the
//! `OpenBLAS` that `SciPy` ships, so they are Photutils' to the last bit on Linux on x86-64.

use super::examples::prints;
use super::{BARYON, baryon_build, build_runtime, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds `sample.byn` reads, both relative: samples, means and gradients, then harmonic
/// fits. On Linux both are 0, every bit, as the C library is glibc, as Photutils' was when
/// recording. Elsewhere samples get 1e-14, the bound the chief designer approved for the
/// platform's last-bit differences in its maths functions (2026-12-13), and harmonic fits 1e-4
/// of the largest sample, the bound the chief designer approved for them there (2026-12-21), as
/// each fit's samples come from an ellipse the iteration has moved.
fn sample_tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0 0"
    } else {
        "1e-14 1e-4"
    }
}

/// The two numbers `fit.byn` reads: `0 0`, every bit, on Linux. Elsewhere, as the chief
/// designer approved (2026-12-21): each quantity with a stated error within 3 times the larger
/// of the two sides' errors, every other quantity in shape only, and model pixels within 1e-6
/// relative. Each fit iterates, so a last-bit difference in the platform's maths functions can
/// steer it to a slightly different stop, by about the fit's own error; Photutils does the same
/// when its maths library changes.
fn fit_tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0 0"
    } else {
        "3 1e-6"
    }
}

/// `EllipseSample` and the harmonic fits give Photutils' values, to the last bit on Linux and
/// elsewhere within [`sample_tolerance`], in 60 recorded cases: every integrator, mask or none,
/// ellipses on, partly off and wholly off the image, linear and geometric steps and up to three
/// passes of clipping.
#[test]
fn samples_and_harmonics_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/isophote/sample.byn");
    let directory = package("photutils-isophote-sample", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/isophote");
    fs::copy(fixtures.join("sample.txt"), directory.join("sample.txt"))?;
    fs::write(directory.join("tolerance.txt"), sample_tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// `Ellipse.fit_image` gives Photutils' isophotes, to the last bit on Linux and elsewhere
/// within [`fit_tolerance`], all 34 quantities of each, in 40 recorded fits of galaxy images:
/// every integrator, masks, fixed parameters, linear and geometric steps, inner and outer limits
/// and isophotes measured without fitting, in a debug and a release build (roadmap 1.9.2045); and
/// `build_ellipse_model` of every fifth fit gives Photutils' image within the same bound, and
/// `find_center` finds Photutils' centres, or raises its error, from five starts on each image.
#[test]
fn image_fits_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/isophote/fit.byn");
    let directory = package("photutils-isophote-fit", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/isophote");
    fs::copy(fixtures.join("fit.txt"), directory.join("fit.txt"))?;
    fs::copy(fixtures.join("model.txt"), directory.join("model.txt"))?;
    fs::copy(fixtures.join("centre.txt"), directory.join("centre.txt"))?;
    fs::write(directory.join("tolerance.txt"), fit_tolerance())?;
    build_runtime();
    for (mode, name) in [(&[][..], "debug"), (&["--release"][..], "release")] {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).current_dir(&directory).output()?;
        assert!(ran.status.success(), "{name}: {}", stderr(&ran));
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n", "{name}");
    }
    Ok(())
}

/// A mask of another shape and harmonic fits with too few samples raise with their messages,
/// and an ellipse wholly off the image samples nothing, as Photutils' does.
#[test]
fn bad_isophote_arguments_raise_their_errors() -> io::Result<()> {
    prints(
        "photutils-isophote-errors",
        include_str!("../fixtures/isophote/errors.byn"),
        "mask must have the same shape as the image\n\
         17 0 nan nan None\n\
         Improper input: func input vector length N=5 must not exceed func output vector \
         length M=4\n\
         Improper input: func input vector length N=3 must not exceed func output vector \
         length M=2\n",
    )
}

/// The integrators' name constants choose Photutils' samples, and `get_names` lists its names
/// (roadmap 4.7.17).
#[test]
fn isophote_names_are_photutils() -> io::Result<()> {
    prints(
        "photutils-isophote-names",
        include_str!("../fixtures/isophote/names.byn"),
        include_str!("../fixtures/isophote/names.txt"),
    )
}

/// Fits that Photutils never returns from end, and arguments that cannot be sampled or drawn
/// raise where they hung or stopped the program (roadmap 1.9.1281 to 1.9.1289, Neon's issues
/// #1817 to #1825).
#[test]
fn isophotes_at_the_edges_of_their_arguments_end_or_raise() -> io::Result<()> {
    prints(
        "photutils-isophote-limits",
        include_str!("../fixtures/isophote/limits.byn"),
        include_str!("../fixtures/isophote/limits.txt"),
    )
}

/// The reference page's two examples run and print the output the page shows.
#[test]
fn the_reference_s_isophote_examples_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-isophote.md");
    for example in 1..=2 {
        let block = page.split("```python\n").nth(example).unwrap_or_default();
        let program = &block[..block.find("```").unwrap_or_default()];
        let shown = page.split("```text\n").nth(example).unwrap_or_default();
        let shown = &shown[..shown.find("```").unwrap_or_default()];
        prints(
            &format!("photutils-isophote-page-{example}"),
            program,
            shown,
        )?;
    }
    Ok(())
}
