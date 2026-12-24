//! `images.analysis`, scikit-image's functions on arrays (roadmap 4.8.42 to 4.8.44).

use super::images::{page_holds, printed};
use std::io;

/// Every function gives what scikit-image 0.26.0 gives on two drawn pictures, as
/// `record_analysis.py` recorded it.
#[test]
fn the_functions_give_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis",
        include_str!("../fixtures/images/analysis.byn"),
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/analysis.txt"));
    Ok(())
}

/// Pictures without a pixel, NaN, infinity and settings that make no sense raise an error, or give
/// the result the reference names.
#[test]
fn mistakes_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-errors",
        include_str!("../fixtures/images/analysis_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_errors.txt")
    );
    Ok(())
}

/// Each program of the reference page prints what the page says.
#[test]
fn the_analysis_page_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-analysis",
        include_str!("../../../../docs/reference/image-analysis.md"),
        2,
    )
}

/// Each program of the guide "Coming from scikit-image" prints what the page says.
#[test]
fn the_scikit_image_guide_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "coming-from-scikit-image",
        include_str!("../../../../docs/guide/coming-from-scikit-image.md"),
        5,
    )
}
