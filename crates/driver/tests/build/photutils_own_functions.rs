//! Photutils-Baryon with functions of a program's own: background estimators, windows and penalty
//! operators (roadmap 4.7.34), against what Photutils 3.1.1 printed in
//! `tests/fixtures/own_functions/`.

use super::examples::prints;
use super::photutils_psf::example_of;
use std::io;

/// `Background2D` with a background and a noise of the program's own, after no clipper and three
/// others, and `LocalBackground` with a background of the program's own, print what Photutils
/// prints. So do the matching kernels with the program's own window and penalty operator, and
/// Photutils' messages for those it refuses.
#[test]
fn functions_of_your_own_match_photutils() -> io::Result<()> {
    prints(
        "photutils-own-functions",
        include_str!("../fixtures/own_functions/own.byn"),
        include_str!("../fixtures/own_functions/own.txt"),
    )
}

/// The two pages' examples of functions of your own print what the pages show.
#[test]
fn the_reference_s_examples_of_your_own_functions_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-background.md");
    let section = page.split("### An estimator of your own").nth(1);
    let (program, shown) = example_of(section.unwrap_or_default());
    prints("photutils-own-estimator-page", program, shown)?;
    let page = include_str!("../../../../docs/reference/photutils-psf-matching.md");
    let section = page.split("### A window or a penalty of your own").nth(1);
    let (program, shown) = example_of(section.unwrap_or_default());
    prints("photutils-own-window-page", program, shown)
}
