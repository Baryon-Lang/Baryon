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
    let directory = package("photutils-catalog", &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/catalog");
    fs::copy(fixtures.join("catalog.txt"), directory.join("catalog.txt"))?;
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "done\n");
    Ok(())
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
