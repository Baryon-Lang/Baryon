//! Small members of Photutils-Baryon that a check of every public member added (roadmap 4.7.46),
//! against what Photutils 3.1.1 printed in `tests/fixtures/photutils_small/`.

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
