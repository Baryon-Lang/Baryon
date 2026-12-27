//! Photutils-Baryon's isophotes, `photutils.isophote` (roadmap 4.7.13), against the samples,
//! harmonic fits and image fits Photutils 3.2.0 recorded in `tests/fixtures/isophote/`, the faults
//! of 3.1.1 that 3.2.0 fixed (roadmap 4.7.65), what 3.2.0 added (4.7.75), and the module's errors.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use super::{BARYON, baryon_build, build_runtime, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds `sample.byn` reads, both relative: samples, means and gradients, then harmonic fits.
/// Photutils fits its harmonics by singular values and Baryon by orthogonal columns, so the last
/// digits differ (roadmap 4.7.65).
const SAMPLE_TOLERANCE: &str = "1e-12 1e-11";

/// The two bounds `fit.byn` reads: a quantity's, against its size or its own stated error, and a
/// model image's, relative. Each fit iterates to a stop, which carries the harmonics' last digits
/// further; an isophote that they would steer elsewhere is marked `unsteady` by the recorder and
/// not compared.
const FIT_TOLERANCE: &str = "1e-6 1e-8";

/// The two bounds `options.byn` reads: the fits', against a quantity's size or its own stated
/// error, and the measurements', the same way. Nothing iterates in a measurement, so it is as close
/// as the harmonic fits; a fit whose clipping a last bit could change is marked `unsteady`.
const OPTIONS_TOLERANCE: &str = "1e-7 1e-9";

/// `EllipseSample` and the harmonic fits give Photutils' values in 60 recorded cases: every
/// integrator, mask or none, ellipses on, partly off and wholly off the image, linear and geometric
/// steps and up to three passes of clipping.
#[test]
fn samples_and_harmonics_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/isophote/sample.byn");
    let directory = package("photutils-isophote-sample", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/isophote");
    fs::copy(fixtures.join("sample.txt"), directory.join("sample.txt"))?;
    fs::write(directory.join("tolerance.txt"), SAMPLE_TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// `Ellipse.fit_image` gives Photutils' isophotes, all 34 quantities of each, in 40 recorded fits
/// of galaxy images: every integrator, masks, fixed parameters, linear and geometric steps, inner
/// and outer limits and isophotes measured without fitting, in a debug and a release build
/// (roadmap 1.9.2045); `build_ellipse_model` of every fifth fit gives Photutils' image, and
/// `find_center` finds Photutils' centres from five starts on each image.
#[test]
fn image_fits_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/isophote/fit.byn");
    let shared = include_str!("../fixtures/isophote/fit_cases.byn");
    let directory = package(
        "photutils-isophote-fit",
        &[("main.byn", program), ("fit_cases.byn", shared)],
    )?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/isophote");
    fs::copy(fixtures.join("fit.txt"), directory.join("fit.txt"))?;
    fs::copy(fixtures.join("model.txt"), directory.join("model.txt"))?;
    fs::copy(fixtures.join("centre.txt"), directory.join("centre.txt"))?;
    fs::write(directory.join("tolerance.txt"), FIT_TOLERANCE)?;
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
         At least 5 data points are required for the harmonic fit, got 4\n\
         At least 3 data points are required for the harmonic fit, got 2\n",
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

/// The arrays of an `IsophoteList` have the types of Photutils 3.2.0, what one sample cannot give
/// is NaN, and the table reads back from CSV with its whole numbers (roadmap 1.14.62). The first
/// four lines are Photutils' own output.
#[test]
fn isophote_lists_have_photutils_types() -> io::Result<()> {
    prints(
        "photutils-isophote-types",
        include_str!("../fixtures/isophote/types.byn"),
        "[ 1 13 13 13 14 19 29 43] 0 [ 0 10 10 10 12 10 20 10]\n\
         [0 0 0 0 0 0 0 0] True [2.22222222 3.33333333 5.         7.5       ]\n\
         nan nan nan 0.0 nan\n\
         [ nan   1.   1.   5.  11.  31.  62. 143.]\n\
         True True\n\
         8 True [0 0 0 0 0 0 0 0] nan\n",
    )
}

/// What Photutils 3.1.1 got wrong and 3.2.0 fixed: centres half a pixel off with the nearest
/// pixel and from `find_center`, settings that stayed in the caller's ellipse, an ellipticity
/// held at 0, a first ellipse that is a circle, a masked central pixel, pixels of NaN, images with
/// no isophotes, and the model of a galaxy whose angle is near 0 (roadmap 4.7.65).
#[test]
fn isophote_faults_fixed_in_photutils_3_2_are_not_here() -> io::Result<()> {
    let small = "AstropyUserWarning: Too small sample to warrant a fit. SMA is ";
    let failed = "AstropyUserWarning: No meaningful fit was possible. The first isophote (sma=8.0) \
                  failed with stop code ";
    let inner = [
        "0.982767788589379",
        "0.8934252623539809",
        "0.8122047839581644",
        "0.738367985416513",
        "0.6712436231059209",
        "0.6102214755508372",
        "0.5547467959553065",
        "0.5043152690502787",
    ]
    .map(|sma| format!("{small}{sma}\n"))
    .concat();
    let warnings = format!(
        "{inner}\
         AstropyUserWarning: Input image contains nonfinite values (NaN or inf) that were \
         automatically masked.\n\
         {failed}5 because the ellipse diverged or no meaningful intensity gradient could be \
         measured. Check the starting ellipse, or try a slightly different sma_start.\n\
         {small}8.0\n\
         {failed}3 because it has too few valid data points or its harmonic fit failed. Check \
         that the starting ellipse is inside the image and that its data are not masked.\n"
    );
    prints_and_warns(
        "photutils-isophote-faults",
        include_str!("../fixtures/isophote/faults.byn"),
        include_str!("../fixtures/isophote/faults.txt"),
        &warnings,
    )
}

/// Fits that Photutils never returns from end, and arguments that cannot be sampled or drawn
/// raise where they hung or stopped the program (roadmap 1.9.1281 to 1.9.1289, Neon's issues
/// #1817 to #1825).
#[test]
fn isophotes_at_the_edges_of_their_arguments_end_or_raise() -> io::Result<()> {
    prints_and_warns(
        "photutils-isophote-limits",
        include_str!("../fixtures/isophote/limits.byn"),
        include_str!("../fixtures/isophote/limits.txt"),
        "AstropyUserWarning: Too small sample to warrant a fit. SMA is 55.0\n\
         AstropyUserWarning: Too small sample to warrant a fit. SMA is 33.75\n",
    )
}

/// `sigma_clip` and `max_center_shift` of `fit_image`, and `measure_isophotes`, give the isophotes
/// Photutils 3.2.0 recorded from twenty of the galaxies above: 660 fitted, 247 of them with the
/// centre at its limit, and 160 measured (roadmap 4.7.75).
#[test]
fn clipped_limited_and_measured_isophotes_match_photutils() -> io::Result<()> {
    let directory = package(
        "photutils-isophote-options",
        &[
            ("main.byn", include_str!("../fixtures/isophote/options.byn")),
            (
                "fit_cases.byn",
                include_str!("../fixtures/isophote/fit_cases.byn"),
            ),
        ],
    )?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/isophote");
    fs::copy(fixtures.join("fit.txt"), directory.join("fit.txt"))?;
    fs::copy(fixtures.join("options.txt"), directory.join("options.txt"))?;
    fs::write(directory.join("tolerance.txt"), OPTIONS_TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A list's model image, its table read back into a list, an image measured along either, an
/// ellipse as an aperture and how the classes print are Photutils 3.2.0's, line for line, and
/// every argument these refuse raises with its message (roadmap 4.7.75).
#[test]
fn isophote_lists_draw_read_back_and_print_as_photutils() -> io::Result<()> {
    let refused = "\
        max_center_shift must be 0 or more, got -1.0\n\
        max_center_shift must be 0 or more, got nan\n\
        sigma_clip cannot be used with sclip or n_clip\n\
        sigma_clip cannot be used with sclip or n_clip\n\
        step must be above 0, got 0.0\n\
        ellipticity must be below 1, got 1.0\n\
        An aperture can be made only for an ellipse with a positive semimajor axis length and an \
        ellipticity smaller than 1\n\
        step must be a positive finite number, got 0.0\n\
        step must be a positive finite number, got inf\n\
        The 'sma' column must contain finite, nonnegative values. The value in row 1 is -1.0.\n\
        The 'ellipticity' column must contain finite values that are at least 0 and less than 1. \
        The value in row 1 is 1.0.\n\
        The 'orientation' column must contain finite values. The value in row 1 is nan.\n\
        The 'orientation_err' column must contain finite or NaN values. The value in row 1 is \
        inf.\n\
        The 'x_center' column must contain finite values. The value in row 1 is inf.\n\
        The 'y_center' column must contain finite values. The value in row 1 is nan.\n";
    let expected = include_str!("../fixtures/isophote/lists.txt").to_owned() + refused;
    prints(
        "photutils-isophote-lists",
        include_str!("../fixtures/isophote/lists.byn"),
        &expected,
    )
}

/// The reference page's three examples run and print the output the page shows.
#[test]
fn the_reference_s_isophote_examples_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-isophote.md");
    for example in 1..=3 {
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
