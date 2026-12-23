//! Indexing Photutils-Baryon's lists of sources (roadmap 4.7.20), against what Photutils 3.1.1
//! printed in `tests/fixtures/source_indexing/`.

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
