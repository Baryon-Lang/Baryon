//! Photutils-Baryon's centroids, `photutils.centroids` (roadmap 4.7.7), against the centroids
//! Photutils 3.1.1 recorded in `tests/fixtures/centroids/`, and Photutils' errors. The centres of
//! mass are `NumPy`'s pairwise sums in `NumPy`'s order, so they are Photutils' to the last bit on
//! every platform; the quadratic centroids solve their least-squares fits with Baryon's own
//! decomposition where `NumPy` uses LAPACK, so they agree to 1e-13 pixels; the centres of symmetry
//! are Photutils' to the last bit; and the Gaussian centroids, whose fits go through Baryon's own
//! decomposition too, agree to 1e-12 pixels.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds `centroids.byn` reads: the centres of mass to the last bit, the quadratic centroids
/// within 1e-13 pixels, and the centres of symmetry to the last bit.
const TOLERANCE: &str = "0 1e-13 0";

/// `centroid_com`, `centroid_quadratic`, `centroid_symmetry` and `centroid_sources` with the
/// first two give Photutils' centroids in 180 recorded cases: the centres of mass to the last
/// bit, the quadratic centroids within 1e-13 pixels, the centres of symmetry to [`TOLERANCE`],
/// NaN where Photutils gives NaN.
#[test]
fn centroids_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/centroids/centroids.byn");
    let directory = package("photutils-centroids", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/centroids");
    fs::copy(
        fixtures.join("centroids.txt"),
        directory.join("centroids.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// `centroid_1dg` and `centroid_2dg`, alone and through `centroid_sources`, give Photutils'
/// centroids and errors in 180 recorded cases, within 1e-12 pixels.
#[test]
fn gaussian_centroids_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/centroids/gaussian.byn");
    let directory = package("photutils-gaussian-centroids", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/centroids");
    fs::copy(
        fixtures.join("gaussian.txt"),
        directory.join("gaussian.txt"),
    )?;
    let bound = "1e-12";
    fs::write(directory.join("tolerance.txt"), bound)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Bad arguments raise Photutils' errors with its messages, and the cases where Photutils
/// warns give its values: a box cut to the image, a peak on the edge, an image that sums to 0,
/// a flat image.
#[test]
fn bad_centroids_raise_photutils_errors() -> io::Result<()> {
    prints_and_warns(
        "photutils-centroid-errors",
        include_str!("../fixtures/centroids/errors.byn"),
        "data and mask must have the same shape\n\
         All data values are masked or nonfinite\n\
         fit_boxsize must have an odd value for both axes\n\
         fit_boxsize must be > 0\n\
         fit_boxsize is too small. 6 values are required to fit a 2D quadratic polynomial.\n\
         xpos and ypos must have the same length\n\
         xpos and ypos must contain only finite values\n\
         xpos, ypos values contain points outside the input data\n\
         box_size must have an odd value for both axes\n\
         footprint must contain at least one True value\n\
         mask and data must have the same shape\n\
         The cutout for the source at (1.5, 2.0) is completely masked. Please check your input \
         mask and footprint. Also note that footprint must be a small, local footprint.\n\
         [5.80632412 3.75450683]\n\
         [6.29590458 3.60320617]\n\
         [nan nan]\n\
         [4. 0.]\n\
         [6.20411733 2.8462514 ] [3.72873569 6.23764215]\n\
         data must have at least 4 pixels along each axis\n\
         radius must be at least 1 and less than half of the smaller dimension of data minus \
         one half\n\
         radius must be at least 1 and less than half of the smaller dimension of data minus \
         one half\n\
         data and mask must have the same shape\n\
         [nan nan]\n\
         [6.29917512 3.60015041]\n\
         data and mask must have the same shape\n\
         data and error must have the same shape\n\
         error and data must have the same shape\n\
         Initial guess is outside of provided bounds\n\
         Input data must have a nonzero sum and nonconstant values to fit 1D Gaussians.\n\
         [6.3 3.6]\n",
        "AstropyUserWarning: Input data contains nonfinite values (e.g., NaN or inf) \
         that were automatically masked.\n\
         AstropyUserWarning: 'fit_boxsize' was clamped to the upper bound and reduced to \
         (1, 3) to keep odd values for both axes\n\
         AstropyUserWarning: 'fit_boxsize' was clamped to the upper bound (9, 11)\n\
         AstropyUserWarning: maximum value is at the edge of the data and its position \
         was returned. No quadratic fit was performed\n",
    )
}

/// `centroid_sources` takes single numbers for the position of one source, in each of its forms, and
/// gives arrays of one value as Photutils does (roadmap 4.7.67).
#[test]
fn one_source_takes_single_numbers() -> io::Result<()> {
    prints(
        "photutils-centroids-one-source",
        include_str!("../fixtures/centroids/one_source.byn"),
        include_str!("../fixtures/centroids/one_source.txt"),
    )
}

/// `CentroidQuadratic` with a box of other rows than columns gives Photutils' centroids, errors
/// and warnings.
#[test]
fn quadratic_boxes_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/centroids/boxes.byn");
    let shown = include_str!("../fixtures/centroids/boxes.txt");
    let warned = include_str!("../fixtures/centroids/boxes_warnings.txt");
    prints_and_warns("photutils-quadratic-boxes", program, shown, warned)
}

/// Many sources, divided among the cores, have the centroids each has alone, bit for bit; their
/// warnings come in their order, and a source without a pixel raises.
#[test]
fn many_sources_have_the_centroids_of_each() -> io::Result<()> {
    prints(
        "photutils-centroids-many",
        include_str!("../fixtures/centroids/many.byn"),
        include_str!("../fixtures/centroids/many.txt"),
    )
}

/// The centroids page's examples, read from the page itself, print what the page shows.
#[test]
fn the_reference_s_centroids_examples_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-centroids.md");
    let programs = page.split("```python\n").skip(1);
    let shown = page.split("```text\n").skip(1);
    let mut examples = 0;
    for (program, shown) in programs.zip(shown) {
        let program = &program[..program.find("```").unwrap_or_default()];
        let shown = &shown[..shown.find("```").unwrap_or_default()];
        prints(
            &format!("photutils-centroids-page-{examples}"),
            program,
            shown,
        )?;
        examples += 1;
    }
    assert_eq!(examples, 2);
    Ok(())
}
