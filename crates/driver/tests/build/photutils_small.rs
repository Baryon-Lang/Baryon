//! Small members of Photutils-Baryon that a check of every public member added (roadmap 4.7.46),
//! against what Photutils 3.1.1 printed in `tests/fixtures/photutils_small/`, and the faults of 3.1.1
//! that Photutils 3.2.0 fixes, against what 3.2.0 printed in `tests/fixtures/photutils_later/`. The
//! angles of pixel apertures too, in `tests/fixtures/photutils_angles/` (roadmap 4.7.71).

use super::examples::prints;
use std::io;

/// Boxes inside, across and off the edges of an image, and an aperture's mask, share the pixels
/// Photutils says. The labels of two segmentation images map to each other both ways as in
/// Photutils, pixels that became background included, and wrong calls are refused with its
/// messages.
#[test]
fn overlaps_and_label_mappings_match_photutils() -> io::Result<()> {
    prints(
        "photutils-small",
        include_str!("../fixtures/photutils_small/small.byn"),
        include_str!("../fixtures/photutils_small/small.txt"),
    )
}

/// Where Photutils 3.1.1 is wrong, Baryon gives what 3.2.0 gives (roadmap 4.7.64): infinite pixels
/// and flat images have no peaks, a box with exactly the allowed share of masked pixels is used, the
/// sky of overlapping stars is drawn once, a star's image whose origin is near a corner is drawn
/// whole, and two stars with fewer pixels than parameters between them are not fitted.
#[test]
fn faults_fixed_in_photutils_3_2_are_not_here() -> io::Result<()> {
    prints(
        "photutils-later",
        include_str!("../fixtures/photutils_later/later.byn"),
        include_str!("../fixtures/photutils_later/later.txt"),
    )
}

/// `theta` of an ellipse, a rectangle and their rings carries its unit, so a PSF or another aperture
/// turned by it is turned as in Photutils (roadmap 4.7.71). A PSF read the plain radians as degrees.
#[test]
fn an_aperture_s_angle_goes_into_a_psf_as_in_photutils() -> io::Result<()> {
    prints(
        "photutils-angles",
        include_str!("../fixtures/photutils_angles/angles.byn"),
        include_str!("../fixtures/photutils_angles/angles.txt"),
    )
}
