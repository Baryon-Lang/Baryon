//! Photutils-Baryon's source catalog, `photutils.segmentation.SourceCatalog` (roadmap 4.7.10),
//! against the catalogs Photutils 3.1.1 recorded in `tests/fixtures/catalog/`, and its errors. Its
//! sums run in Photutils' order, `NumPy`'s pairwise sums and two-lane `einsum` included, so every
//! property is Photutils' to the last bit.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value, a property may stray from Photutils': 0, every bit, on every
/// platform, since Baryon's maths functions are correctly rounded (roadmap 3.31.3).
const TOLERANCE: &str = "0";

/// `SourceCatalog` gives Photutils' properties, to [`TOLERANCE`], in 60 recorded catalogs of
/// blended sources: masks, non-finite pixels, error and background images, convolved data, local
/// backgrounds, every aperture mask method and Kron parameters; its Kron, circular and flux-radius
/// photometry agree too, as do its cutouts, `make_cutouts` and 35 catalogs of a second image
/// measured with a detection catalog. Quadratic centroids whose 3 x 3 box has a masked pixel,
/// whose pseudo-inverse comes from a singular value decomposition, agree within 1e-13.
/// `select_labels` gives each source of every catalog, in another order and without one of them,
/// the values it has in the whole catalog.
#[test]
fn catalogs_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/catalog/catalog.byn");
    assert_eq!(
        checked("photutils-catalog", program, &["catalog.txt"])?,
        "done\n"
    );
    Ok(())
}

/// Each source's Kron, circular and local background apertures are Photutils' in 24 recorded
/// catalogs with masks and detection catalogs, and `AperturePhotometry` measures in each Kron
/// aperture what Photutils does in the ellipse, 52 of them ellipses of equal axes where Photutils
/// gives a circle (card 262). The plotting methods draw what each aperture's `plot` draws, and
/// bad radii and Kron parameters raise their errors.
#[test]
fn the_sources_apertures_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/catalog/apertures.byn");
    assert_eq!(
        checked("photutils-catalog-apertures", program, &["apertures.txt"])?,
        "181 Kron apertures compared\n\
         16 apertures drawn alike: True\n\
         radius must be > 0\n\
         radius must have one value per source, 8\n\
         kron_params[0] must be > 0\n"
    );
    Ok(())
}

/// What Photutils 3.2.0 added gives its values in the same 24 catalogs, measured with errors:
/// `segment_flux_area`, the covariances of the centroids' errors, and circular and Kron
/// photometry about each kind of centroid with each way of treating other sources. An unknown
/// centroid or method raises its error.
#[test]
fn chosen_centroids_and_mask_methods_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/catalog/choices.byn");
    let recorded = ["apertures.txt", "choices.txt"];
    assert_eq!(
        checked("photutils-catalog-choices", program, &recorded)?,
        "2704 fluxes compared\n\
         centroid must be 'isophotal', 'windowed', 'quadratic', or 'adaptive', got 'middle'\n\
         Invalid aperture_mask_method value\n\
         Invalid aperture_mask_method value\n"
    );
    Ok(())
}

/// The adaptive moments give Photutils 3.2.0's values in the same 24 catalogs: fits, fluxes and
/// masked fractions to the last bit, their errors within 1e-12 and places on the sky within 1e-8.
/// Each limit stops the fits Photutils' stops, and bad limits raise its errors. A source taken with
/// `catalog[i]` has the whole catalog's fit to the last bit, or says that it lacks the pixels.
#[test]
fn adaptive_moments_in_a_catalog_match_photutils() -> io::Result<()> {
    let program = include_str!("../fixtures/catalog/adaptive.byn");
    let recorded = ["apertures.txt", "adaptive.txt"];
    assert_eq!(
        checked("photutils-catalog-adaptive", program, &recorded)?,
        "181 fits compared, 181 alike alone, 0 not held\nlimits: True\nadaptive_max_iter must be an \
         integer in the range [1, 2147483647], got 0\nadaptive_max_shift must be a positive \
         number, got 0.0\nadaptive_max_moment must be a finite positive number, got -1.5\n\
         scale must be a finite positive number, got -1.5\n0 15.000000\n8 nan 14\n\
         source 7 was taken from its catalog with [i], which keeps the image around it alone; take it \
         with select_label to measure further out\n\
         source 7 was taken from its catalog with [i], which keeps the image around it alone; take it \
         with select_label to measure further out\n"
    );
    Ok(())
}

/// Builds `program` as the package `name`, with the reader `cases.byn` beside it, runs it beside
/// the recorded files `recorded` and [`TOLERANCE`] in `tolerance.txt`, and returns what it printed.
///
/// # Errors
///
/// When writing the package, copying a file, or starting `baryon` or the program fails.
///
/// # Panics
///
/// When the program does not build or does not exit with status 0.
fn checked(name: &str, program: &str, recorded: &[&str]) -> io::Result<String> {
    let cases = include_str!("../fixtures/catalog/cases.byn");
    let directory = package(name, &[("main.byn", program), ("cases.byn", cases)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/catalog");
    for file in recorded {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// Images of another shape, bad settings, an empty segmentation image, a radius or fraction
/// out of range and a negative flag raise Photutils' `ValueError` messages, and flags decode
/// to Photutils' names.
#[test]
fn bad_catalog_arguments_raise_their_errors() -> io::Result<()> {
    prints(
        "photutils-catalog-errors",
        include_str!("../fixtures/catalog/errors.byn"),
        "segmentation_image and data must have the same shape\n\
         data and error must have the same shape\n\
         local_bkg_width must be >= 0\n\
         Invalid aperture_mask_method value\n\
         kron_params must have 2 or 3 elements\n\
         segmentation_image must have at least one nonzero label\n\
         radius must be > 0\n\
         fraction must be > 0 and <= 1\n\
         array must have the same shape as data\n\
         mode must be 'partial' or 'trim'\n\
         detection_catalog must have same segmentation_image as the input segmentation_image\n\
         label [2] is invalid (not in this catalog)\n\
         labels [0, 7] are invalid (not in this catalog)\n\
         0 [] []\n\
         detection_catalog must hold every source of segmentation_image\n\
         Flag value must be a nonnegative integer\n\
         ['edge_touch', 'kron_undefined']\n",
    )
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_catalog_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-catalog.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-catalog-page", program, shown)
}

/// The reference page's cutouts example runs and prints the output the page shows.
#[test]
fn the_reference_s_cutouts_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-catalog.md");
    let block = page.split("```python\n").nth(2).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(2).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-catalog-cutouts-page", program, shown)
}

/// The reference page's detection catalog example runs and prints the output the page shows.
#[test]
fn the_reference_s_detection_catalog_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-catalog.md");
    let block = page.split("```python\n").nth(3).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(3).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-catalog-detection-page", program, shown)
}

/// The reference page's example of choosing sources runs and prints the output the page shows,
/// which is what Photutils prints.
#[test]
fn the_reference_s_choosing_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-catalog.md");
    let section = page
        .split("### Choosing sources\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-catalog-choosing-page", program, shown)
}

/// The reference page's table of chosen columns, with positions, units and magnitudes, builds and
/// prints what the page shows.
#[test]
fn the_reference_s_table_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-catalog.md");
    let section = page
        .split("### Choosing the table's columns\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-catalog-table-page", program, shown)
}

/// The reference page's example of the sources' apertures runs and prints the output the page
/// shows, which is what Photutils prints.
#[test]
fn the_reference_s_apertures_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-catalog.md");
    let section = page
        .split("### The sources' apertures\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-catalog-apertures-page", program, shown)
}

/// The page's photometry of a faint star beside a bright one prints what Photutils 3.2.0 does.
#[test]
fn the_page_s_other_centroids_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-catalog.md");
    let section = page
        .split("### Photometry about another centroid\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-catalog-centroids-page", program, shown)
}

/// The orientations of a catalog and of `ApertureStats` go into an aperture's `theta` as they are,
/// and the flux is Photutils' (roadmap 4.7.69). They were plain degrees, which it read as radians.
#[test]
fn an_orientation_turns_an_aperture_as_in_photutils() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-catalog.md");
    let section = page
        .split("### An aperture of a source's shape\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("photutils-catalog-orientation-page", program, shown)
}
