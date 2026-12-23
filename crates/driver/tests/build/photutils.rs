//! Photutils-Baryon's `photutils.datasets` (roadmap 4.7.2) and `photutils.aperture` (roadmap 4.7.4
//! and 4.7.5), built and run: the noiseless example images, the circle-pixel overlap, aperture
//! photometry and aperture statistics against the values Photutils 3.1.1 recorded in
//! `tests/fixtures/photutils/`, the noise generators against their distributions, and Photutils'
//! errors for bad input.
//!
//! `tests/fixtures/photutils/record.py` writes the recorded files. The last test checks the
//! transition guide's coverage list, `docs/reference/photutils-coverage.md`, against the 197
//! public names it recorded.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The directory of the recorded files.
fn fixtures() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/photutils")
}

/// How far, relative to the value or 1, a value may stray from Photutils' where the C library
/// is not glibc, as Photutils' was when it recorded them: 1e-14, the bound the chief designer
/// approved for the platform's last-bit differences in `asin` and `sin` (2026-12-13). On Linux
/// it is 0, every bit.
fn tolerance() -> &'static str {
    if cfg!(target_os = "linux") {
        "0"
    } else {
        "1e-14"
    }
}

/// Builds `program` as the package `name`, copies the recorded files `recorded` beside it, with
/// `tolerance.txt` holding [`tolerance`], runs it there and returns what it printed.
///
/// # Errors
///
/// When writing the package, copying a file, or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build or does not exit with status 0.
fn printed(name: &str, program: &str, recorded: &[&str]) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    for file in recorded {
        fs::copy(fixtures().join(file), directory.join(file))?;
    }
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The noiseless 4- and 100-Gaussian images agree with Photutils' row sums, column sums and
/// sampled pixels to 1e-14.
#[test]
fn gaussian_images_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/gaussians.byn");
    assert_eq!(
        printed("photutils-gaussians", program, &["gaussians.txt"])?,
        "done\n"
    );
    Ok(())
}

/// `circular_overlap_grid`, exact and subpixel, gives Photutils' fractions to the last bit on
/// Linux and to [`tolerance`] elsewhere. The
/// geometry is internal to the library, so the test puts its file in the package, where the
/// program imports it as its own module.
#[test]
fn circle_overlap_matches_photutils_to_the_bit() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/circle_overlap.byn");
    let geometry = include_str!("../../library/photutils_geometry.byn");
    let directory = package(
        "photutils-circle-overlap",
        &[("main.byn", program), ("photutils_geometry.byn", geometry)],
    )?;
    fs::copy(
        fixtures().join("circle_overlap.txt"),
        directory.join("circle_overlap.txt"),
    )?;
    fs::write(directory.join("tolerance.txt"), tolerance())?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
}

/// `aperture_photometry` with circular, elliptical and rectangular apertures and annuli gives
/// Photutils' sums and errors in 60 recorded calls for each of the seven shapes, exact, centre
/// and subpixel, with and without an error image and a mask, with apertures partly and wholly
/// off the image: every bit on Linux, [`tolerance`] elsewhere.
#[test]
fn aperture_photometry_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/aperture.byn");
    assert_eq!(
        printed(
            "photutils-aperture",
            program,
            &[
                "aperture.txt",
                "annulus.txt",
                "ellipse.txt",
                "elliptical_annulus.txt",
                "rectangle.txt",
                "rectangular_annulus.txt",
                "polygon.txt",
            ]
        )?,
        "done\n"
    );
    Ok(())
}

/// `AperturePhotometry` gives Photutils' fluxes, errors, areas and quality flags for 140
/// recorded calls on images with NaN and infinite pixels, every value to the bit on Linux and
/// [`tolerance`] elsewhere, and names the flags as Photutils does.
#[test]
fn aperture_photometry_flags_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/flags.byn");
    assert_eq!(
        printed("photutils-flags", program, &["flags.txt"])?,
        "['partial_overlap', 'masked_pixels', 'non_finite_data', 'non_finite_error']\n\
         ['masked_pixels', 'all_masked']\n\
         done\n"
    );
    Ok(())
}

/// `AperturePhotometry` with a list of apertures, of one shape or of several, gives Photutils'
/// fluxes, errors, areas and flags for 48 recorded calls, segmentation masking included, and the
/// bits each aperture gives alone; its table, its decoded flags and Photutils' messages for an
/// empty list and for positions that differ.
#[test]
fn several_apertures_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/several.byn");
    let output = printed("photutils-several", program, &["several.txt"])?;
    let expected = "  \
         \x20id  x_center  y_center        flux  flux_err       area  flags\n\
         0   1      20.0      15.0  323.882715       NaN  27.274334     16\n\
         1   2      52.0      20.0  208.477647       NaN  17.115277     18\n\
         {1: [['non_finite_data', 'all_masked'], ['non_finite_data']], \
         2: [[], ['partial_overlap', 'non_finite_data']]}\n\
         apertures must not be empty\n\
         Input apertures must all have identical positions\n\
         Input apertures must all have identical positions\n\
         done\n";
    assert_eq!(output, expected);
    Ok(())
}

/// The aperture page's two programs that measure several apertures run and print what the page
/// shows, which is what Photutils prints for the same image.
#[test]
fn the_aperture_page_s_several_apertures_examples_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-aperture.md");
    let section = page
        .split("### Several apertures at once\n")
        .nth(1)
        .unwrap_or_default();
    let blocks = |kind: &str| -> Vec<String> {
        section
            .split(kind)
            .skip(1)
            .take(2)
            .map(|block| block[..block.find("```").unwrap_or_default()].to_owned())
            .collect()
    };
    let programs = blocks("```python\n");
    let shown = blocks("```text\n");
    prints("photutils-circles-page", &programs[0], &shown[0])?;
    prints("photutils-shapes-page", &programs[1], &shown[1])
}

/// `ApertureStats` gives Photutils' 66 statistics, bounding box and flags for each of the five
/// positions of 56 recorded calls, eight per aperture shape, on images with NaN and infinite
/// pixels, with and without an error image, a mask, sigma clipping, `ddof` and a local
/// background: every value to the bit on Linux and [`tolerance`] elsewhere. It refuses bad
/// arguments with Photutils' messages and sets and names the clipping and centroid flags as
/// Photutils does.
#[test]
fn aperture_stats_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/aperture_stats.byn");
    assert_eq!(
        printed("photutils-aperture-stats", program, &["aperture_stats.txt"])?,
        "data and error must have the same shape\n\
         data and mask must have the same shape\n\
         Invalid sum_method: 'foo'\n\
         subpixels must be a strictly positive integer\n\
         ddof must be a nonnegative integer\n\
         local_bkg must be scalar or have the same length as the input aperture\n\
         local_bkg must not contain any nonfinite (e.g., inf or NaN) values\n\
         ['undefined_shape', 'centroid_outside_bbox'] ['sigma_clipped', 'all_clipped']\n\
         [20480, 20480, 4608, 1536]\n\
         done\n"
    );
    Ok(())
}

/// `ApertureStats` with a segmentation image gives Photutils' table, flags, cutouts and masks for
/// 50 recorded calls, ten per `mask_method`, and the same bits for apertures chosen by id; then
/// its messages for labels, a method and an id that do not fit.
#[test]
fn masked_aperture_stats_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/stats_masked.byn");
    assert_eq!(
        printed("photutils-stats-masked", program, &["stats_masked.txt"])?,
        "[2] 1 {2: ['partial_overlap', 'non_finite_data']}\n\
         BoundingBox(ixmin=49, ixmax=56, iymin=17, iymax=24)\n\
         7 is not a valid source ID number\n\
         mask_method must be one of ('none', 'mask', 'source_only', 'background_only', \
         'correct')\n\
         segmentation_image must be input when mask_method is not 'none'\n\
         labels must be input when segmentation_image is input and mask_method is not 'none'\n\
         labels [21] are not present in the segmentation_image\n\
         labels must have the same length as the number of aperture positions\n\
         done\n"
    );
    Ok(())
}

/// The `ApertureStats` page's crowded-field program, read from the page itself, prints what the
/// page shows, which is what Photutils prints for the same image.
#[test]
fn the_reference_s_crowded_field_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-aperture-stats.md");
    let section = page.split("## Crowded fields\n").nth(1).unwrap_or_default();
    let block = |kind: &str| -> String {
        let rest = section.split(kind).nth(1).unwrap_or_default();
        rest[..rest.find("```").unwrap_or_default()].to_owned()
    };
    prints(
        "photutils-crowded-page",
        &block("```python\n"),
        &block("```text\n"),
    )
}

/// The `ApertureStats` page's example, read from the page itself, prints the table the page
/// shows: the four sources of Photutils' example image.
#[test]
fn the_reference_s_aperture_stats_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-aperture-stats.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    assert_eq!(
        printed("photutils-aperture-stats-page", program, &[])?,
        shown
    );
    Ok(())
}

/// `plot` draws every aperture shape's outline and a bounding box as the stored reference file
/// `apertures.svg`, which was checked by eye against Photutils' drawing of the same apertures
/// with matplotlib: black by default, in a color given, a filled ring and frame with their
/// holes, and shifted by `origin`.
#[test]
fn apertures_are_plotted_as_the_reference_file() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/plot.byn");
    let directory = package("photutils-plot", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("apertures.svg"))?;
    let reference = fs::read_to_string(fixtures().join("apertures.svg"))?;
    assert_eq!(
        drawn, reference,
        "apertures.svg differs from the reference file"
    );
    Ok(())
}

/// A `PolygonAperture`'s area, perimeter, corner count and bounding box, and its corners
/// stored counterclockwise, are Photutils' to the bit.
#[test]
fn polygon_properties_are_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/polygon.byn");
    assert_eq!(
        printed("photutils-polygon", program, &[])?,
        "64.9519052838329 30.000000000000004 6 5 16 16 25\n\
         12.0 14.0 4 10 15 20 24\n\
         4.0 0.0\n\
         4.0 3.0\n\
         0.0 3.0\n\
         0.0 0.0\n"
    );
    Ok(())
}

/// `to_mask` of every aperture shape gives Photutils' bounding boxes and weights for 84 recorded
/// apertures: every bit on Linux, [`tolerance`] elsewhere.
#[test]
fn aperture_masks_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/masks.byn");
    assert_eq!(
        printed("photutils-masks", program, &["masks.txt"])?,
        "done\n"
    );
    Ok(())
}

/// `BoundingBox` and `ApertureMask` print what Photutils prints for the same calls on a mask
/// that runs off the image, its errors included.
#[test]
fn mask_methods_are_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/mask_methods.byn");
    assert_eq!(
        printed("photutils-mask-methods", program, &[])?,
        "-1 5 2 8\n\
         6 6 4.5 1.5 -1.5 4.5 1.5 7.5\n\
         6 6 242.000000\n\
         161.668693325667\n\
         12.802470917522\n\
         18 143.918693325667\n\
         -1 9 0 8\n\
         2 5 2 5\n\
         True\n\
         True\n\
         ixmin must be <= ixmax\n\
         iymin must be <= iymax\n\
         mask data and bounding box must have the same shape\n\
         mask and data must have the same shape\n"
    );
    Ok(())
}

/// The apertures and annuli and `aperture_photometry` raise Photutils' messages for bad input.
#[test]
fn aperture_errors_are_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/aperture_errors.byn");
    assert_eq!(
        printed("photutils-aperture-errors", program, &[])?,
        "'r' must be a positive scalar\n\
         'r' must be a positive scalar\n\
         'positions' must not contain any nonfinite (e.g., NaN or inf) positions\n\
         'positions' must be a (x, y) pixel position or a list or array of (x, y) pixel \
         positions, e.g., [(x1, y1), (x2, y2), (x3, y3)]\n\
         Invalid mask method: 'foo'\n\
         subpixels must be a strictly positive integer\n\
         error and data must have the same shape\n\
         mask and data must have the same shape\n\
         'r_in' must be a positive scalar\n\
         'r_out' must be greater than 'r_in'\n\
         'r_out' must be a positive scalar\n\
         'a' must be a positive scalar\n\
         'b' must be a positive scalar\n\
         'a_out' must be greater than 'a_in'\n\
         'b_out' must be greater than 'b_in'\n\
         'b_in' must be a positive scalar\n\
         'w' must be a positive scalar\n\
         'w_out' must be greater than 'w_in'\n\
         'h_out' must be greater than 'h_in'\n\
         'vertex_offsets' must have shape (n_vertices, 2), got (3, 3)\n\
         'vertex_offsets' must define a polygon with at least 3 vertices, got 2\n\
         'vertex_offsets' must not contain any nonfinite values\n\
         'vertex_offsets' defines a degenerate polygon with zero area (vertices are collinear \
         or coincident)\n\
         'vertex_offsets' must not contain repeated consecutive vertices\n\
         'vertex_offsets' must define a simple polygon, but its edges self-intersect\n\
         data and error must have the same shape\n\
         data and mask must have the same shape\n\
         Invalid method: 'foo'\n\
         Flag value must be a nonnegative integer\n"
    );
    Ok(())
}

/// The noise generators repeat for a seed, draw from the distribution asked for, and raise
/// Photutils' messages.
#[test]
fn noise_has_its_distribution_and_photutils_errors() -> io::Result<()> {
    let program = include_str!("../fixtures/photutils/noise.byn");
    let output = printed("photutils-noise", program, &[])?;
    let failed: Vec<&str> = output
        .lines()
        .filter(|line| line.ends_with(": NO"))
        .collect();
    assert!(failed.is_empty(), "{output}");
    let messages: Vec<&str> = output
        .lines()
        .filter(|line| !line.ends_with(": yes"))
        .collect();
    assert_eq!(
        messages,
        [
            "'mean' must be input",
            "'stddev' must be input for Gaussian noise",
            "Invalid distribution: uniform. Use either 'gaussian' or 'poisson'.",
            "data must not contain any negative values",
        ]
    );
    assert_eq!(output.lines().count(), 33);
    Ok(())
}

/// The synthetic star field example prints its model's size, peak and flux, which are
/// Photutils', and the noise its seeds give.
#[test]
fn synthetic_star_field_builds_and_runs() -> io::Result<()> {
    let program = include_str!("../../../../docs/examples/synthetic_star_field.byn");
    assert_eq!(
        printed("example-synthetic-star-field", program, &[])?,
        "model: 300 by 500, peak 111.399\n\
         total flux above the background: 76315.909\n\
         with photon noise: mean 5.5103, model mean 5.5088\n\
         noise per pixel: 3.804\n"
    );
    Ok(())
}

/// The aperture photometry example prints the four sources' sums and errors, which are
/// Photutils'.
#[test]
fn aperture_photometry_example_builds_and_runs() -> io::Result<()> {
    let program = include_str!("../../../../docs/examples/aperture_photometry.byn");
    assert_eq!(
        printed("example-aperture-photometry", program, &[])?,
        "aperture area 1256.637 pixels\n\
         source 1 at (160, 70): 10028.785 +- 175.680, whole 12415.574\n\
         source 2 at (25, 40): 5607.155 +- 175.680, whole 5607.743\n\
         source 3 at (150, 25): 8482.300 +- 175.680, whole 8482.300\n\
         source 4 at (90, 60): 49357.192 +- 175.680, whole 50232.182\n"
    );
    Ok(())
}

/// The transition guide's coverage list names each of Photutils 3.1.1's 197 public names once,
/// under its subpackage, with a status the guide defines.
#[test]
fn every_photutils_name_is_in_the_coverage_list() -> io::Result<()> {
    let recorded = fs::read_to_string(fixtures().join("public_names.txt"))?;
    let expected: BTreeSet<String> = recorded.lines().map(str::to_owned).collect();
    assert_eq!(expected.len(), 197);
    let guide =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference/photutils-coverage.md");
    let text = fs::read_to_string(guide)?;
    let mut listed = BTreeSet::new();
    let mut subpackage = String::new();
    for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            subpackage = heading.trim_matches('`').replace("photutils.", "");
            if subpackage == "photutils" {
                subpackage = "(top level)".to_owned();
            }
            continue;
        }
        let Some(row) = line.strip_prefix("| `") else {
            continue;
        };
        let (name, rest) = row.split_once("` |").unwrap_or((row, ""));
        let status = rest.split(" | ").next().unwrap_or("").trim();
        assert!(
            ["Mapped", "Not provided", "Not yet built"].contains(&status),
            "`{name}` has status `{status}`"
        );
        let entry = format!("{subpackage} {name}");
        assert!(listed.insert(entry.clone()), "{entry} is listed twice");
    }
    let missing: Vec<&String> = expected.difference(&listed).collect();
    let extra: Vec<&String> = listed.difference(&expected).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "missing {missing:?}, extra {extra:?}"
    );
    Ok(())
}
