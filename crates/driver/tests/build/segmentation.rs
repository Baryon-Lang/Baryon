//! Photutils-Baryon's source segmentation, `photutils.segmentation` (roadmap 4.7.9), against the
//! thresholds and segmentation images Photutils 3.1.1 recorded in
//! `tests/fixtures/segmentation/`, and Photutils' errors. The thresholds are `NumPy`'s
//! pairwise sums in `NumPy`'s order, so they are Photutils' to the last bit on every platform,
//! and the labels are whole numbers, so they match exactly.

use super::examples::prints;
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

/// Bad arguments raise Photutils' errors with its messages, and the small cases print
/// Photutils' values: lookups by label, a copy edited apart from its original, an image with no
/// labels, nothing found, and a threshold from a background image and a noise image.
#[test]
fn bad_segmentation_raises_photutils_errors() -> io::Result<()> {
    prints(
        "photutils-segmentation-errors",
        include_str!("../fixtures/segmentation/errors.byn"),
        "All-zero footprint is not supported.\n\
         border_width must be smaller than half the array size in any dimension\n\
         border_width must be a positive integer\n\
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
         [2. 2. 2. 2. 2.]\n",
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
