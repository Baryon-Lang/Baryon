//! Photutils-Baryon's `Segment` and segment outlines, `photutils.segmentation` (roadmap
//! 4.7.16), against the segments and Shapely polygons Photutils 3.1.1 recorded in
//! `tests/fixtures/segments/`, and their errors. Outlines are pixel corners, whole numbers less
//! a half, so they match exactly.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// `Segment`, `get_polygon` and `polygons` give Photutils' segments and outlines on 120
/// recorded label images: every area, box and cutout, every ring vertex for vertex, holes,
/// corner-touching pixels and labels in several pieces included, and every patch's vertices to
/// the last bit.
#[test]
fn segments_and_outlines_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/segments/segments.byn");
    let directory = package("photutils-segments", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/segments");
    fs::copy(
        fixtures.join("segments.txt"),
        directory.join("segments.txt"),
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// A segment's cutout of data of another shape, a label the image lacks, a piece an outline
/// lacks and a colour that is not one raise `ValueError`, with Photutils' message where
/// Photutils has one; an image with no labels has no colour table.
#[test]
fn bad_segments_raise_photutils_errors() -> io::Result<()> {
    prints(
        "photutils-segments-errors",
        include_str!("../fixtures/segments/errors.byn"),
        "2 2.0 (-0.5, -0.5, 3.5, 2.5)\n\
         data must have the same shape as the segmentation array\n\
         label [7] is invalid\n\
         labels [5, 9] are invalid\n\
         piece 2 is out of range for 2 pieces\n\
         piece -1 is out of range for 2 pieces\n\
         label [3] is invalid\n\
         Invalid RGBA argument: '#zz000000'\n\
         (3, 4) 1.0 0.0 0.5019607843137255\n\
         True True\n",
    )
}

/// The segmentation page's fourth example, a label's segment and outline, runs and prints the
/// output the page shows.
#[test]
fn the_reference_s_outline_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-segmentation.md");
    let block = page.split("```python\n").nth(4).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(5).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-outline-page", program, shown)
}

/// The segmentation page's fifth example, drawing each label's outline over an image, runs and
/// prints the output the page shows.
#[test]
fn the_reference_s_drawing_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-segmentation.md");
    let block = page.split("```python\n").nth(5).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(6).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-drawing-page", program, shown)
}
