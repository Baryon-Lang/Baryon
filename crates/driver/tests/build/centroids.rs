//! Photutils-Baryon's centroids, `photutils.centroids` (roadmap 4.7.7), against the centroids
//! Photutils 3.1.1 recorded in `tests/fixtures/centroids/`, and Photutils' errors. The centres
//! of mass are `NumPy`'s pairwise sums in `NumPy`'s order, so they are Photutils' to the last
//! bit on every platform; the quadratic centroids solve their least-squares fits with Baryon's
//! own decomposition where `NumPy` uses LAPACK, so they agree to 1e-13 pixels.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The bounds `centroids.byn` reads, the same on every platform: the centres of mass to the
/// last bit, and the quadratic centroids within 1e-13 pixels.
const TOLERANCE: &str = "0 1e-13";

/// `centroid_com`, `centroid_quadratic` and `centroid_sources` with either give Photutils'
/// centroids in 120 recorded cases: the centres of mass to the last bit, the quadratic
/// centroids within 1e-13 pixels, NaN where Photutils gives NaN.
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

/// Bad arguments raise Photutils' errors with its messages, and the cases where Photutils
/// warns give its values: a box cut to the image, a peak on the edge, an image that sums to 0,
/// a flat image.
#[test]
fn bad_centroids_raise_photutils_errors() -> io::Result<()> {
    prints(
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
         [6.20411733 2.8462514 ] [3.72873569 6.23764215]\n",
    )
}

/// The centroids page's example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_centroids_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-centroids.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-centroids-page", program, shown)
}
