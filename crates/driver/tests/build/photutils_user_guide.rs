//! Calls written as Photutils' user guide (roadmap 4.7.57) and the examples in its functions' own
//! descriptions (4.7.61) write them, against what Photutils 3.1.1 printed in
//! `tests/fixtures/photutils_user_guide/` and `photutils_descriptions/`.

use super::examples::prints;
use std::io;

/// A star model of the program's own is fitted, `fit_fwhm` and `fit_2dgaussian` take a list of
/// places, a grouper gives the groups as one object, and `circular_footprint`, an array of whole
/// numbers, grows, shrinks, opens and closes masks, all as in Photutils.
#[test]
fn calls_of_the_user_guide_match_photutils() -> io::Result<()> {
    prints(
        "photutils-user-guide",
        include_str!("../fixtures/photutils_user_guide/calls.byn"),
        include_str!("../fixtures/photutils_user_guide/calls.txt"),
    )
}

/// The flags of a list, a border and square boxes given as one number, `CentroidQuadratic` as the
/// centroid of many sources, and values known along a line, all as in Photutils.
#[test]
fn calls_of_the_descriptions_match_photutils() -> io::Result<()> {
    prints(
        "photutils-descriptions",
        include_str!("../fixtures/photutils_descriptions/calls.byn"),
        include_str!("../fixtures/photutils_descriptions/calls.txt"),
    )
}
