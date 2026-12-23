//! The files behind `images.paths` (roadmap 4.8.14): curves, what they fill and what a pen draws
//! along them, against what Shapely gives.

use super::images::printed_beside;
use std::io;

/// Filled and stroked curves cover what `paths.py` worked out with Shapely, and small ones what a
/// pencil says.
#[test]
fn paths_cover_what_their_definitions_say() -> io::Result<()> {
    let found = printed_beside(
        "images-paths",
        include_str!("../fixtures/images/paths.byn"),
        &[
            (
                "images_paths_curves.byn",
                include_str!("../../library/images_paths_curves.byn"),
            ),
            (
                "images_paths_areas.byn",
                include_str!("../../library/images_paths_areas.byn"),
            ),
            (
                "images_paths_strokes.byn",
                include_str!("../../library/images_paths_strokes.byn"),
            ),
            ("raster.byn", include_str!("../../library/raster.byn")),
        ],
        &["paths_in.npy", "paths_masks.npy"],
    )?;
    assert_eq!(found, PATHS);
    Ok(())
}

/// What `paths.byn` prints.
const PATHS: &str = "\
fills: equal
strokes: equal
dashed: equal
curves
round a circle: 1.000140
3, 4, 5: 12.0
a parabola: 1.4789428575
there and back: 1.5000000000 (0.0, 0.0, 0.75, 0.0)
cut in two, the shape stays: True
box: 3.000 4.000 7.000 8.000
no nodes: 0.0 0
the same node over and over: 2
areas
28.0 24.0
24.0
[[0.125 0.5   0.125]
 [0.    0.5   0.   ]
 [0.125 0.5   0.125]]
wider than the picture: 9.0
beside it: 0.0
huge: 9.0
nothing: 0.0
strokes
miter: 80.000
round: 79.140
bevel: 78.000
miter past its limit: 78.000
butt: 40.000, three dots 0.000, one 0.000
round: 52.558, three dots 9.413, one 12.558
square: 56.000, three dots 12.000, one 16.000
round a square: 80.0
its corners: 40.0
wider than its bend: 1.000
no width: 0.0
dashes
[(0.0, 6.0), (10.0, 16.0)]
[(3.0, 9.0), (13.0, 19.0)] [(1.0, 7.0), (11.0, 17.0)]
[(0.0, 8.0), (16.0, 20.0)] [(8.0, 14.0), (18.0, 24.0)]
[(0.0, 5.0)] []
[(5.0, 5.0), (15.0, 15.0)] [(0.0, 0.1)]
";
