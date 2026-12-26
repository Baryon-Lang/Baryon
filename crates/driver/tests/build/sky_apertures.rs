//! Photutils' sky apertures in `photutils.aperture` (roadmap 4.7.6) against the systems
//! Photutils 3.1.1 recorded in `tests/fixtures/sky_apertures/`, its error messages and the
//! reference page's example. The positions go through `astrobaryon.wcs`, which is written from
//! the FITS WCS papers rather than from wcslib, so values agree within the bounds the fixture
//! names, not to the bit.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// Builds and runs the fixture program `program` in a package with the fixture files `files`,
/// and returns what it prints.
fn fixture_output(name: &str, program: &str, files: &[&str]) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sky_apertures");
    for file in files {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// 40 random systems, five kinds of projection, frame and distortion, carry the six pixel
/// apertures to the sky and the six sky apertures, from ICRS and Galactic positions, to pixels
/// as Photutils does: positions within 1e-11 degrees or 1e-8 pixels, sizes within 1e-8 of
/// themselves and angles within 1e-6 degrees.
#[test]
fn sky_apertures_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/apertures.byn");
    let files = ["apertures.txt", "systems.fits"];
    let printed = fixture_output("photutils-sky-apertures", program, &files)?;
    assert_eq!(printed, "done\n");
    Ok(())
}

/// One `SkyCoord` holding 81 positions goes to pixels through the 40 systems, by
/// `world_to_pixel`, `skycoord_to_pixel` and the seven sky apertures, with the bits a list of the
/// same positions gives; a `SkyCoord` of no positions is refused.
#[test]
fn many_positions_in_one_coordinate_match_a_list_of_them() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/arrays.byn");
    let printed = fixture_output("photutils-sky-arrays", program, &["systems.fits"])?;
    assert_eq!(
        printed,
        "58320 pixels compared, 0 differ\n\
         'positions' must hold at least one position\n\
         'positions' must hold at least one position\n"
    );
    Ok(())
}

/// 20 systems measure an image through sky apertures with `wcs=` as Photutils does:
/// `aperture_photometry`, `AperturePhotometry` and `ApertureStats`, their sums, areas and
/// centroids, and the sky centroids and orientations, within the bounds the fixture names.
#[test]
fn photometry_with_sky_apertures_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/photometry.byn");
    let files = ["photometry.txt", "systems.fits"];
    let printed = fixture_output("photutils-sky-photometry", program, &files)?;
    assert_eq!(printed, "done\n");
    Ok(())
}

/// `SourceCatalog` with `wcs=` gives Photutils' sky centroids (plain, ICRS, windowed and
/// quadratic), bounding-box corners, centroid errors and orientations for 20 catalogs, within
/// the bounds `catalog.byn` states.
#[test]
fn sky_catalog_matches_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/catalog.byn");
    let files = ["catalog.txt", "systems.fits"];
    let printed = fixture_output("photutils-sky-catalog", program, &files)?;
    assert_eq!(printed, "done\n");
    Ok(())
}

/// The covariances of the three centroids' errors on the sky are Photutils 3.2.0's in the same
/// 20 catalogs, and `select_labels` gives each source its own.
#[test]
fn sky_error_covariances_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/covariances.byn");
    let files = ["catalog.txt", "covariances.txt", "systems.fits"];
    let printed = fixture_output("photutils-sky-covariances", program, &files)?;
    assert_eq!(printed, "132 covariances compared\n");
    Ok(())
}

/// `compute_pixel_areas` and `compute_pixel_area_map`, with each kind of step, give
/// Photutils' areas through 20 systems within 1e-8 of themselves, and raise its messages.
#[test]
fn pixel_areas_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/areas.byn");
    let files = ["areas.txt", "systems.fits"];
    let printed = fixture_output("photutils-pixel-areas", program, &files)?;
    assert_eq!(
        printed,
        "shape must be two positive integers\n\
         step must be a positive integer or None\n\
         step must be None when interpolate=False\n\
         x and y must have the same shape\n\
         done\n"
    );
    Ok(())
}

/// `SkyPolygonAperture` through 20 systems gives Photutils' stored offsets, perimeter, sky
/// corners, `to_pixel` and photometry, and `PolygonAperture.to_sky` its sky polygon, within
/// the bounds `polygons.byn` states.
#[test]
fn sky_polygons_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/polygons.byn");
    let files = ["polygons.txt", "systems.fits"];
    let printed = fixture_output("photutils-sky-polygons", program, &files)?;
    assert_eq!(printed, "done\n");
    Ok(())
}

/// `as_ellipse=True` carries circles and rings both ways through 40 systems as Photutils
/// does, within the bounds `ellipses.byn` states.
#[test]
fn circles_as_ellipses_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/ellipses.byn");
    let files = ["ellipses.txt", "systems.fits"];
    let printed = fixture_output("photutils-sky-ellipses", program, &files)?;
    assert_eq!(printed, "done\n");
    Ok(())
}

/// Sizes that are not above zero or not ordered, a position a `SIN` projection cannot place
/// and a pixel outside it raise Photutils' `ValueError`s, word for word.
#[test]
fn bad_sky_apertures_raise_photutils_errors() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/errors.byn");
    let printed = fixture_output("photutils-sky-aperture-errors", program, &["systems.fits"])?;
    assert_eq!(
        printed,
        include_str!("../fixtures/sky_apertures/errors.txt")
    );
    Ok(())
}

/// The reference page's sky aperture example runs and prints what the page shows, which is
/// what Photutils prints for the same system.
#[test]
fn the_reference_s_sky_aperture_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-sky-apertures.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-sky-aperture-page", program, shown)
}

/// The catalog page's sky example runs and prints what the page shows, which is what
/// Photutils prints for the same image and system.
#[test]
fn the_catalog_page_s_sky_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-catalog.md");
    let section = page
        .split("### Sky properties\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-sky-catalog-page", program, shown)
}

/// The utilities page's pixel area example runs and prints what the page shows, which is what
/// Photutils prints for the same system.
#[test]
fn the_utilities_page_s_pixel_area_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-utils.md");
    let section = page.split("## Pixel areas\n").nth(1).unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-pixel-area-page", program, shown)
}

/// The utilities page's example of the errors of a position prints what Photutils 3.2.0 does.
#[test]
fn the_utilities_page_s_errors_on_the_sky_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-utils.md");
    let section = page.split("## Errors of positions on the sky\n").nth(1);
    let (program, shown) = super::photutils_psf::example_of(section.unwrap_or_default());
    prints("photutils-sky-covariance-page", program, shown)
}

/// `pixel_to_sky_covariance` and the places on the sky of the stars that `PSFPhotometry` and
/// `IterativePSFPhotometry` fit, given `wcs` or an `NDData` with one, are Photutils 3.2.0's through
/// 20 systems, within the bounds `stars.byn` states, and what they cannot use raises its messages.
#[test]
fn sky_places_of_stars_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/stars.byn");
    let files = ["catalog.txt", "stars.txt", "systems.fits"];
    assert_eq!(
        fixture_output("photutils-sky-stars", program, &files)?,
        "covariance must be symmetric\n\
         covariance must be positive semidefinite\n\
         covariance must be broadcastable to the shape of x and y followed by (2, 2)\n\
         x and y must have the same shape\n\
         64 stars compared\n\
         wcs must have exactly one celestial longitude axis and one celestial latitude axis\n"
    );
    Ok(())
}

/// The utilities page's `data_properties` example with a WCS runs and prints what the page
/// shows, which is what Photutils prints for the same image and system.
#[test]
fn the_utilities_page_s_sky_data_properties_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-utils.md");
    let section = page
        .split("## `gini` and `data_properties`\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-sky-data-properties-page", program, shown)
}

/// The datasets page's `make_wcs` example runs and prints what the page shows, which is what
/// Photutils prints.
#[test]
fn the_datasets_page_s_make_wcs_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-datasets.md");
    let section = page
        .split("## A world coordinate system\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-make-wcs-page", program, shown)
}

/// Every position on the sky that comes back is one `SkyCoord` of many (roadmap 4.7.56): it has a
/// length, an index, a slice and a loop, goes as it is into a sky aperture and a match with a
/// catalog, and holds one position or none for a catalog of one source or none. The numbers are
/// what Photutils 3.1.1 prints. A list of positions in two frames is an error, as in `AstroPy`, for
/// polygons too, and one of positions made and transformed is one column of the table.
#[test]
fn sky_positions_come_back_as_one_coordinate() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/chains.byn");
    prints(
        "photutils-sky-chains",
        program,
        "\
4 [150.117801 150.114999 150.112197 150.120603] [2.2056 2.2056 2.2056 2.2056]
150.117801 150.114999 150.112197 150.120603 
[150.114999 150.112197] 2.205600
[ 989.056 1483.585 1978.113  494.528]
[150.117801 150.114999 150.112197 150.120603]
[1 3] [0.506 0.517]
1 [150.112197]
0 []
2 [150.120603 150.117801]
[150.120597 150.117795] [150.120603 150.117801]
[2.2  2.2  2.21]
'positions' must have one frame: use `transform_to` on the others first
'positions' must have one frame: use `transform_to` on the others first
[150.120597 150.117795]
",
    )
}

/// `SkyPillAperture` and `SkyPillAnnulus` through the 40 systems give Photutils 3.2.0's
/// `to_pixel` and photometry, and `PillAperture` and `PillAnnulus` its `to_sky`, within the
/// bounds `pills.byn` states.
#[test]
fn sky_pills_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_apertures/pills.byn");
    let files = ["pills.txt", "systems.fits"];
    let printed = fixture_output("photutils-sky-pills", program, &files)?;
    assert_eq!(printed, "done\n");
    Ok(())
}
