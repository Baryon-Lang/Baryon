//! Photutils-Baryon's source segmentation, `photutils.segmentation` (roadmap 4.7.9), against the
//! thresholds and segmentation images Photutils 3.1.1 recorded in
//! `tests/fixtures/segmentation/`, and Photutils' errors. The thresholds are `NumPy`'s
//! pairwise sums in `NumPy`'s order, so they are Photutils' to the last bit on every platform,
//! and the labels are whole numbers, so they match exactly.

use super::examples::prints;
use super::library_warnings::prints_and_warns;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// `detect_threshold`, `detect_sources` and `SegmentationImage`'s edits give Photutils'
/// results in 160 recorded cases: every threshold to the last bit, and every segmentation
/// image, with its labels, areas, slices and missing labels, and every source mask exactly.
#[test]
fn segmentation_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/segmentation/segmentation.byn");
    let directory = package("photutils-segmentation", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/segmentation");
    fs::copy(
        fixtures.join("segmentation.txt"),
        directory.join("segmentation.txt"),
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// `make_2dgaussian_kernel` gives Photutils' kernels to the last bit in 20 recorded cases of
/// every mode, and `SourceFinder` Photutils' segmentation images in 20 recorded cases, with and
/// without deblending, masks and either connectivity.
#[test]
fn kernels_and_the_finder_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/segmentation/finder.byn");
    let directory = package("photutils-finder", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/segmentation");
    fs::copy(fixtures.join("finder.txt"), directory.join("finder.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// How far, relative to the value, a flux, error or area may stray from Photutils': 0, every bit,
/// on every platform, since Baryon's maths functions are correctly rounded (roadmap 3.31.3).
const MASKING_TOLERANCE: &str = "0";

/// `AperturePhotometry` with segmentation masking gives Photutils' fluxes, errors and areas, to
/// [`MASKING_TOLERANCE`], and its flags in 80 recorded cases: every masking method on deblended
/// blends with NaN pixels, four aperture shapes, every pixel method, some masks, some error
/// images, positions on sources, off them and partly off the image, and labels of 0 or none.
#[test]
fn segmentation_masking_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/segmentation/masking.byn");
    let directory = package("photutils-masking", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/segmentation");
    fs::copy(fixtures.join("masking.txt"), directory.join("masking.txt"))?;
    fs::write(directory.join("tolerance.txt"), MASKING_TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// Bad arguments raise Photutils' errors with its messages, and the small cases print
/// Photutils' values: lookups by label, a copy edited apart from its original, an image with no
/// labels, nothing found, a threshold from a background image and a noise image, and two stars
/// deblended or, with a contrast of 1, left whole, and `AperturePhotometry`'s segmentation
/// arguments checked in Photutils' order.
#[test]
fn bad_segmentation_raises_photutils_errors() -> io::Result<()> {
    prints_and_warns(
        "photutils-segmentation-errors",
        include_str!("../fixtures/segmentation/errors.byn"),
        "All-zero footprint is not supported.\n\
         border must be smaller than half the array size in any dimension\n\
         border must be a positive integer\n\
         label [4] is invalid\n\
         new_label must be a nonnegative integer\n\
         start_label must be > 0\n\
         labels [4, 8] are invalid\n\
         mask must have the same shape as the segmentation array\n\
         1 [3 0] 2 [1 1]\n\
         1 3 0 1\n\
         [[0 0 0 0 0]\n \
         [1 0 2 0 0]\n \
         [0 0 0 0 0]\n \
         [0 0 0 0 0]]\n\
         [3 5 7 9] [1 2]\n\
         0 0 False []\n\
         9\n\
         The segmentation image cannot contain negative integers.\n\
         n_pixels must be a positive integer, got 0\n\
         Invalid connectivity=6. Options are 4 or 8\n\
         mask must have the same shape as the input image\n\
         mask must not be True for every pixel. There are no unmasked pixels in the image to \
         detect sources.\n\
         True\n\
         If input background is 2D, then it must have the same shape as the input data.\n\
         If input error is 2D, then it must have the same shape as the input data.\n\
         [2. 2. 2. 2. 2.]\n\
         segmentation_image must have the same shape as data\n\
         segmentation_image must have at least one nonzero label\n\
         n_pixels must be a positive integer, got 0\n\
         n_levels must be a positive integer, got 0\n\
         contrast must be >= 0 and <= 1\n\
         contrast_method must be None, 'basin', or 'saddle'\n\
         mode must be 'exponential', 'linear', or 'sinh'\n\
         Invalid connectivity=6. Options are 4 or 8\n\
         label [3] is invalid\n\
         [[1 1 1 1 0 0]\n \
         [1 1 1 1 0 0]\n \
         [1 1 1 1 2 0]\n \
         [1 1 1 2 2 2]\n \
         [0 0 2 2 2 2]\n \
         [0 0 0 2 2 2]]\n\
         [1]\n\
         Deblending failed for source 1. Please ensure you used the same pixel connectivity in \
         detect_sources and deblend_sources.\n\
         mask_method must be one of ('none', 'mask', 'source_only', 'background_only', \
         'correct')\n\
         labels must have the same length as the number of aperture positions\n\
         segmentation_image must be input when mask_method is not 'none'\n\
         segmentation_image must have the same shape as the data\n\
         labels must be input when segmentation_image is input and mask_method is not 'none'\n\
         labels must have the same length as the number of aperture positions\n\
         labels [5, 7] are not present in the segmentation_image\n\
         labels must have the same length as the number of aperture positions\n\
         [0. 0.] [320 320]\n\
         [3.14159265 3.14159265] [0 0]\n",
        "AstropyUserWarning: Cannot relabel a segmentation image with no nonzero labels\n\
         NoDetectionsWarning: No sources were found. Try lowering the threshold or \
         n_pixels parameters.\n",
    )
}

/// `deblend_sources` gives Photutils' segmentation images in 82 recorded cases: blended
/// stars on skies above and below 0, some with NaN pixels, detected with either connectivity,
/// deblended at 1 to 40 levels in every mode with either contrast method, contrasts from 0 to
/// 1, all labels or some, relabelled or not, and two images of noise whose more than 200
/// markers make the source fall back to the linear mode; and each result's deblending record,
/// as made and after two of its labels are merged.
#[test]
fn deblending_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/segmentation/deblend.byn");
    let directory = package("photutils-deblend", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/segmentation");
    fs::copy(fixtures.join("deblend.txt"), directory.join("deblend.txt"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A crowded field gives Photutils' labels whether a faint part's pixels are flooded alone or, where
/// equal pixels could change places, with the whole source (roadmap 4.7.90): three contrasts, both
/// connectivities, and pixels that are seldom, sometimes and mostly equal.
#[test]
fn a_crowded_field_is_split_as_photutils_splits_it() -> io::Result<()> {
    prints(
        "photutils-deblend-crowded",
        include_str!("../fixtures/segmentation/crowded.byn"),
        include_str!("../fixtures/segmentation/crowded.txt"),
    )
}

/// The segmentation page's example, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_segmentation_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-segmentation.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-segmentation-page", program, shown)
}

/// The page's second example, the record of a deblending, runs and prints the output the page
/// shows.
#[test]
fn the_reference_s_deblending_record_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-segmentation.md");
    let block = page.split("```python\n").nth(2).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(3).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-deblend-record-page", program, shown)
}

/// The page's third example, photometry with a neighbour masked and corrected, runs and
/// prints the output the page shows.
#[test]
fn the_reference_s_masking_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-segmentation.md");
    let block = page.split("```python\n").nth(3).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(4).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-masking-page", program, shown)
}
