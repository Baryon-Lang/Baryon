//! `SegmentationImage.to_regions`, `get_region` and `get_regions` (roadmap 4.7.35), against the
//! regions Photutils 3.1.1 makes with `regions` 0.13, which
//! `tests/fixtures/segment_regions/record.py` prints.

use super::library_warnings::prints_and_warns;
use std::io;

/// Labels with a hole, in several pieces and with pixels that touch at a corner get Photutils'
/// polygons and labels, each as large as its pixels. Their region file reads back as it was, and
/// polygons whose sides do cross, between corners or at one, are still left out of a file.
#[test]
fn the_regions_of_a_segmentation_image_are_photutils() -> io::Result<()> {
    prints_and_warns(
        "segment-regions",
        include_str!("../fixtures/segment_regions/regions.byn"),
        include_str!("../fixtures/segment_regions/regions.txt"),
        "AstropyUserWarning: 'vertices' must define a simple polygon, but its edges \
         self-intersect, skipping: polygon(1,1,5,5,5,1,1,4)\n\
         AstropyUserWarning: 'vertices' must define a simple polygon, but its edges \
         self-intersect, skipping: polygon(1,1,3,3,6,6,6,0,3,3,1,5)\n",
    )
}
