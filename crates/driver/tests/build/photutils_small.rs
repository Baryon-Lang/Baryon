//! Small members of Photutils-Baryon that a check of every public member added (roadmap 4.7.46),
//! and how its classes print (4.7.62), against what Photutils 3.1.1 printed in
//! `tests/fixtures/photutils_small/` and `photutils_prints/`.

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

/// Every class that Photutils writes in its own words prints them: apertures on pixels and on the
/// sky, one, two and 600 of them, what is measured on an image, finders, PSF models and their
/// photometry, and windows, by `print` and inside a list.
#[test]
fn classes_print_as_in_photutils() -> io::Result<()> {
    prints(
        "photutils-prints",
        include_str!("../fixtures/photutils_prints/prints.byn"),
        include_str!("../fixtures/photutils_prints/prints.txt"),
    )
}
