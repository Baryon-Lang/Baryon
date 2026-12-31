//! `images.analysis`, scikit-image's functions on arrays (roadmap 4.8.42 to 4.8.74).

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

/// The functions that compare, thin, colour, clean, turn and resize pictures do so too, as
/// `record_analysis_more.py` recorded it.
#[test]
fn the_later_functions_give_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-more",
        include_str!("../fixtures/images/analysis_more.byn"),
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/analysis_more.txt"));
    Ok(())
}

/// So do local contrast, matched histograms, pictures rebuilt from a seed, the shift between two
/// pictures and the transforms found from points, as `record_analysis_match.py` recorded it.
#[test]
fn matching_and_rebuilding_give_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-match",
        include_str!("../fixtures/images/analysis_match.byn"),
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/analysis_match.txt"));
    Ok(())
}

/// So do superpixels and the colours of L*a*b*, as `record_analysis_superpixels.py` recorded it.
#[test]
fn superpixels_give_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-superpixels",
        include_str!("../fixtures/images/analysis_superpixels.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_superpixels.txt")
    );
    Ok(())
}

/// So do `ransac` and `probabilistic_hough_line` with the same seeds, as `record_analysis_fits.py`
/// recorded, and a shape of the program's own.
#[test]
fn laying_shapes_gives_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-fits",
        include_str!("../fixtures/images/analysis_fits.byn"),
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/analysis_fits.txt"));
    Ok(())
}

/// So do moments, outlines, brightness along a line, projections and deconvolution, as
/// `record_analysis_measure.py` recorded it.
#[test]
fn measuring_and_projecting_give_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-measure",
        include_str!("../fixtures/images/analysis_measure.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_measure.txt")
    );
    Ok(())
}

/// So do areas filled from a point, labels put in order, patches of like colour and `chan_vese`, as
/// `record_analysis_areas.py` recorded it.
#[test]
fn parting_a_picture_gives_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-areas",
        include_str!("../fixtures/images/analysis_areas.byn"),
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/analysis_areas.txt"));
    Ok(())
}

/// So do objects thinned to lines and the filters that find vessels and fibres, as
/// `record_analysis_lines.py` recorded it.
#[test]
fn finding_thin_lines_gives_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-lines",
        include_str!("../fixtures/images/analysis_lines.byn"),
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/analysis_lines.txt"));
    Ok(())
}

/// So do stains, masks and segmentations compared, as
/// `record_analysis_compare.py` recorded it.
#[test]
fn comparing_pictures_gives_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-compare",
        include_str!("../fixtures/images/analysis_compare.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_compare.txt")
    );
    Ok(())
}

/// So do peaks, hollows, the integral image and blocks made one pixel each, as
/// `record_analysis_peaks.py` recorded it.
#[test]
fn peaks_and_sums_give_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-peaks",
        include_str!("../fixtures/images/analysis_peaks.byn"),
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/analysis_peaks.txt"));
    Ok(())
}

/// So do `rolling_ball`, `match_template`, `warp_polar` and `regionprops_table`.
#[test]
fn mistakes_with_backgrounds_and_templates_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-background-errors",
        include_str!("../fixtures/images/analysis_background_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_background_errors.txt")
    );
    Ok(())
}

/// So do the texture functions, and settings at the ends of their range pass.
#[test]
fn mistakes_with_textures_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-texture-errors",
        include_str!("../fixtures/images/analysis_texture_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_texture_errors.txt")
    );
    Ok(())
}

/// So do the functions that find spots, lines and circles, as `record_analysis_spots.py` recorded.
#[test]
fn finding_spots_gives_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-spots",
        include_str!("../fixtures/images/analysis_spots.byn"),
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/analysis_spots.txt"));
    Ok(())
}

/// So do `rolling_ball`, `match_template`, `warp_polar` and `regionprops_table`, as
/// `record_analysis_background.py` recorded.
#[test]
fn backgrounds_and_templates_give_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-background",
        include_str!("../fixtures/images/analysis_background.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_background.txt")
    );
    Ok(())
}

/// So do the texture functions, as `record_analysis_texture.py` recorded.
#[test]
fn textures_give_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-texture",
        include_str!("../fixtures/images/analysis_texture.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_texture.txt")
    );
    Ok(())
}

/// So do the functions that measure noise and take it out, as `record_analysis_denoise.py` recorded.
#[test]
fn taking_noise_out_gives_scikit_images_results() -> io::Result<()> {
    let found = printed(
        "images-analysis-denoise",
        include_str!("../fixtures/images/analysis_denoise.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_denoise.txt")
    );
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

/// So do the later functions; and the noise, which is Baryon's own, is as strong as was asked for.
#[test]
fn mistakes_with_the_later_functions_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-more-errors",
        include_str!("../fixtures/images/analysis_more_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_more_errors.txt")
    );
    Ok(())
}

/// So do the functions that match and rebuild pictures, and those that find transforms.
#[test]
fn mistakes_in_matching_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-match-errors",
        include_str!("../fixtures/images/analysis_match_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_match_errors.txt")
    );
    Ok(())
}

/// So does `slic`, and settings at the ends of their range give a result.
#[test]
fn mistakes_with_superpixels_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-superpixels-errors",
        include_str!("../fixtures/images/analysis_superpixels_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_superpixels_errors.txt")
    );
    Ok(())
}

/// So do the functions that take noise out, and even ground stays as it is.
#[test]
fn mistakes_in_taking_noise_out_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-denoise-errors",
        include_str!("../fixtures/images/analysis_denoise_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_denoise_errors.txt")
    );
    Ok(())
}

/// So do `ransac`, its shapes and `probabilistic_hough_line`.
#[test]
fn mistakes_in_laying_shapes_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-fits-errors",
        include_str!("../fixtures/images/analysis_fits_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_fits_errors.txt")
    );
    Ok(())
}

/// So do the functions that find spots, lines and circles, and tables too large to hold.
#[test]
fn mistakes_in_finding_spots_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-spots-errors",
        include_str!("../fixtures/images/analysis_spots_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_spots_errors.txt")
    );
    Ok(())
}

/// So do the functions for moments, outlines, lines, projections and deconvolution.
#[test]
fn mistakes_in_measuring_and_projecting_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-measure-errors",
        include_str!("../fixtures/images/analysis_measure_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_measure_errors.txt")
    );
    Ok(())
}

/// So do the functions that fill, relabel, join and part pictures.
#[test]
fn mistakes_in_parting_a_picture_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-areas-errors",
        include_str!("../fixtures/images/analysis_areas_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_areas_errors.txt")
    );
    Ok(())
}

/// So do the functions that thin objects and find thin lines.
#[test]
fn mistakes_in_finding_thin_lines_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-lines-errors",
        include_str!("../fixtures/images/analysis_lines_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_lines_errors.txt")
    );
    Ok(())
}

/// So do the functions that compare stains, masks and segmentations.
#[test]
fn mistakes_in_comparing_pictures_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-compare-errors",
        include_str!("../fixtures/images/analysis_compare_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_compare_errors.txt")
    );
    Ok(())
}

/// `flood` and `local_maxima` give what their definitions say on pictures large enough to be shared
/// among the cores.
#[test]
fn areas_and_peaks_of_large_pictures_fit_their_definitions() -> io::Result<()> {
    let found = printed(
        "images-analysis-areas-large",
        include_str!("../fixtures/images/analysis_areas_large.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_areas_large.txt")
    );
    Ok(())
}

/// The functions that count the levels of a picture of floats give for whole numbers what they give
/// for bytes, or what a plain program works out: with few levels, which are counted without a sort,
/// and with many.
#[test]
fn levels_of_floats_are_counted_as_those_of_bytes() -> io::Result<()> {
    let found = printed(
        "images-analysis-levels-large",
        include_str!("../fixtures/images/analysis_levels_large.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_levels_large.txt")
    );
    Ok(())
}

/// So do the functions that find peaks and shrink pictures.
#[test]
fn mistakes_in_finding_peaks_are_refused() -> io::Result<()> {
    let found = printed(
        "images-analysis-peaks-errors",
        include_str!("../fixtures/images/analysis_peaks_errors.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/analysis_peaks_errors.txt")
    );
    Ok(())
}

/// Each program of the reference page prints what the page says.
#[test]
fn the_analysis_page_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-analysis",
        include_str!("../../../../docs/reference/image-analysis.md"),
        13,
    )
}
