//! Photutils-Baryon's morphology and utilities, `photutils.morphology` and `photutils.utils`
//! (roadmap 4.7.14), against the results Photutils 3.2.0 recorded in `tests/fixtures/utils/`,
//! and their errors.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// `gini`, `data_properties`, `calc_total_error`, `circular_footprint`, `CutoutImage` and
/// `ShepardIDWInterpolator` give Photutils' values to the last bit in 196 recorded cases:
/// masks, non-finite pixels, gains of 0, cutouts in every mode partly or wholly off the image,
/// and weighted interpolations.
#[test]
fn utilities_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/utils/utils.byn");
    let directory = package("photutils-utils", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/utils");
    fs::copy(fixtures.join("utils.txt"), directory.join("utils.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Masks and images of another shape, an empty or wholly masked image, a negative gain, a
/// radius of 0, values or weights not one per point, a negative weight and no neighbours raise
/// Photutils' `ValueError` messages.
#[test]
fn bad_utility_arguments_raise_their_errors() -> io::Result<()> {
    prints(
        "photutils-utils-errors",
        include_str!("../fixtures/utils/errors.byn"),
        "mask must have the same shape as data\n\
         data must not be empty\n\
         All pixels in data are masked\n\
         bkg_error must have the same shape as the input data.\n\
         effective_gain must be nonnegative everywhere\n\
         If input effective_gain is 2D, then it must have the same shape as the input data.\n\
         radius must be a positive, finite integer greater than 0\n\
         The number of values must match the number of coordinates.\n\
         All weight values must be nonnegative numbers.\n\
         n_neighbors must be a positive integer\n",
    )
}

/// Every known point as near as the last neighbour is used, so the order of the points does not
/// change a value (roadmap 4.7.66). The numbers are those of Photutils 3.2.0.
#[test]
fn equally_near_points_are_all_used() -> io::Result<()> {
    prints(
        "photutils-utils-ties",
        include_str!("../fixtures/utils/ties.byn"),
        "4 ['35.224334486351', '8.067125096636', '26.432664876075', '52.383203414835'] True\n\
         6 ['35.761410474078', '11.000788165465', '26.432664876075', '52.383203414835'] True\n\
         8 ['35.761410474078', '12.753380070094', '26.432664876075', '52.383203414835'] True\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_utilities_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-utils.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-utils-page", program, shown)
}
