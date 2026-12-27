//! Indexing Photutils-Baryon's lists of sources and apertures (roadmap 4.7.20 and 4.7.36), against
//! what Photutils 3.1.1, and 3.2.0 for the isophotes, printed in `tests/fixtures/source_indexing/`.

use super::examples::prints;
use std::io;

/// A `SourceCatalog` and an `ApertureStats` at a place, a slice, a list, an array of places and a
/// mask, an `IsophoteList` read, sliced, joined and changed, the stars of an `EPSFStars` and a
/// cut of a `SegmentationImage` print what Photutils prints.
#[test]
fn indexing_lists_of_sources_matches_photutils() -> io::Result<()> {
    prints(
        "photutils-source-indexing",
        include_str!("../fixtures/source_indexing/indexing.byn"),
        include_str!("../fixtures/source_indexing/indexing.txt"),
    )
}

/// Each of the fourteen aperture classes at a place, a slice, a list, an array of places and a mask
/// sums the pixels that Photutils' sums, to ten digits on pixels and seven on the sky.
#[test]
fn indexing_apertures_matches_photutils() -> io::Result<()> {
    prints(
        "photutils-aperture-indexing",
        include_str!("../fixtures/source_indexing/apertures.byn"),
        include_str!("../fixtures/source_indexing/apertures.txt"),
    )
}

/// A source taken from a catalog in a loop, which keeps the image around it alone, measures and
/// cuts out what the catalog does, to the bit and under each aperture mask method, and refuses an
/// aperture that reaches past what it keeps.
#[test]
fn a_source_in_a_loop_measures_as_its_catalog_does() -> io::Result<()> {
    prints(
        "photutils-catalog-loop",
        include_str!("../fixtures/source_indexing/loops.byn"),
        include_str!("../fixtures/source_indexing/loops.txt"),
    )
}

/// The Gini coefficients, perimeters and places of extremes, measured when first read, are the same
/// for sources chosen in every way as for the whole catalog, and a detection catalog's perimeters
/// are its own (roadmap 4.7.96).
#[test]
fn chosen_sources_measure_later_what_their_catalog_does() -> io::Result<()> {
    prints(
        "photutils-catalog-when-read",
        include_str!("../fixtures/source_indexing/when_read.byn"),
        "30 False\n26 perimeters of the detection\n0 wrong\n0 wrong\n0 wrong\n",
    )
}
