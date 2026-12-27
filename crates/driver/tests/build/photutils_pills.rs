//! The pill apertures (roadmap 4.7.79): rectangles with round ends and the rings around them, in
//! pixels and on the sky, against what Photutils 3.2.0 recorded in `tests/fixtures/pills/`.

use super::examples::prints;
use super::photutils_psf::{example_of, prints_beside};
use super::{baryon_build, package, stderr};
use std::process::Command;
use std::{fs, io};

/// The areas, boxes, sums and errors of 300 pills and rings, and the weights of 40 masks, are
/// Photutils' to the last bit.
#[test]
fn pills_match_photutils() -> io::Result<()> {
    prints_beside(
        "photutils-pills",
        include_str!("../fixtures/pills/pills.byn"),
        "pills",
        "300 of 300\n",
    )
}

/// Sizes that make no pill or ring raise Photutils' messages.
#[test]
fn bad_pills_raise_their_errors() -> io::Result<()> {
    prints(
        "photutils-pill-errors",
        include_str!("../fixtures/pills/errors.byn"),
        include_str!("../fixtures/pills/errors.txt"),
    )
}

/// `plot` draws a pill with its round ends and a filled ring with its hole.
#[test]
fn plot_draws_pills() -> io::Result<()> {
    let program = include_str!("../fixtures/pills/plot.byn");
    let directory = package("photutils-pill-plot", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("trails.svg"))?;
    assert_eq!(drawn, include_str!("../fixtures/pills/trails.svg"));
    Ok(())
}

/// The pill page's example runs and prints what the page shows.
#[test]
fn the_pill_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/photutils-pill-apertures.md");
    let (program, shown) = example_of(page);
    prints("photutils-pill-page", program, shown)
}
