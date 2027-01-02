//! The files behind `images.paths` (roadmap 4.8.14): curves, what they fill and what a pen draws
//! along them, against what Shapely gives.

use super::images::{page_holds, printed};
use super::images_maths::printed_beside;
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

/// The outlines of a mask are those scikit-image finds, and the curves fitted to them come back to
/// the shapes the masks were made of, with their corners and few nodes.
#[test]
fn outlines_become_curves_of_few_nodes() -> io::Result<()> {
    let found = printed_beside(
        "images-outlines",
        include_str!("../fixtures/images/outlines.byn"),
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
                "images_paths_fit.byn",
                include_str!("../../library/images_paths_fit.byn"),
            ),
            ("raster.byn", include_str!("../../library/raster.byn")),
        ],
        &["outlines_in.npy", "outlines.npy"],
    )?;
    assert_eq!(found, OUTLINES);
    Ok(())
}

/// `images.paths` as a program calls it: shapes, changes, pens and every error.
#[test]
fn paths_become_selections_and_come_back() -> io::Result<()> {
    let found = printed(
        "images-paths-public",
        include_str!("../fixtures/images/paths_public.byn"),
        &[],
    )?;
    assert_eq!(found, PUBLIC);
    Ok(())
}

/// `Path.from_svg` reads what svgpathtools reads, `to_svg` writes what reads back as the same, and
/// text that is no path is an error that says where.
#[test]
fn paths_are_read_and_written_as_svg_text() -> io::Result<()> {
    let found = printed_beside(
        "images-paths-svg",
        include_str!("../fixtures/images/svg.byn"),
        &[],
        &["svg.txt", "svg.npy"],
    )?;
    assert_eq!(found, SVG);
    Ok(())
}

/// Each program of the reference page prints what the page says.
#[test]
fn the_paths_page_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-paths",
        include_str!("../../../../docs/reference/image-paths.md"),
        7,
    )
}

/// What `svg.byn` prints.
const SVG: &str = "\
lengths: equal
boxes: equal
read back the same: 150 of 150
'' is ''
'  ' is ''
'M1 2' is 'M 1,2'
'M1,2 3,4 5,6z' is 'M 1,2 L 3,4 L 5,6 Z'
'm1 2 3 4 5 6zm1 1h2' is 'M 1,2 L 4,6 L 9,12 Z M 2,3 L 4,3'
'M0 0h4v4l-4-4z' is 'M 0,0 L 4,0 L 4,4 Z'
'M.6.5.4-1' is 'M 0.6,0.5 L 0.4,-1'
'M1e1,2E-1L1e+2 0' is 'M 10,0.2 L 100,0'
'M0 0q3 0 3 3t3 3' is 'M 0,0 C 2,0 3,1 3,3 C 3,5 4,6 6,6'
'M0 0c0 1 2 3 4 4s1-1 2 2' is 'M 0,0 C 0,1 2,3 4,4 C 6,5 5,3 6,6'
'M0 0h1zh2' is 'M 0,0 L 1,0 Z M 0,0 L 2,0'
'M0 0a5 5 0 0110 0' is 'M 0,0 C 0,-2.761423749153966 2.238576250846032,-4.999999999999999 \
4.999999999999999,-5 C 7.761423749153966,-5 10,-2.761423749153968 10,0'
'M0 0L0 0L1e-9 123456789' is 'M 0,0 L 0,0 L 1e-09,123456789'
'M0 0a1 1 0 0 0 0 0' is 'M 0,0'
'M0 0a1 1 0 0 0 4 0' is 'M 0,0 C 2.220446049250313e-16,1.104569499661587 0.8954305003384135,2 \
2,2 C 3.104569499661587,2 4,1.1045694996615867 4,0'
'M0 0a1 1e-320 0 0 1 0 9' is 'M 0,0 L 0,9'
'M0 0a1e308 1e308 0 0 1 0 1e-9' is 'M 0,0 L 0,1e-09'
'L1 1' not an SVG path at character 0
'M' not an SVG path at character 1
'M1' not an SVG path at character 2
'M1 2 3' not an SVG path at character 6
'M1 2,' not an SVG path at character 5
'M1 2 L' not an SVG path at character 6
'M1 2 X' not an SVG path at character 5
'1 2' not an SVG path at character 0
'M1 2z3' not an SVG path at character 5
'M1,,2' not an SVG path at character 3
'M1 2a1 1 0 2 0 3 3' not an SVG path at character 11
'M1 .e5' not an SVG path at character 4
'M1 --2' not an SVG path at character 4
'M1e999 0' not an SVG path at character 1
'M1 2é' not an SVG path at character 4
'M0 0 L1e 2' not an SVG path at character 7
";

/// What `paths_public.byn` prints.
const PUBLIC: &str = "\
a box
   0.50 1.00 0.00
   0.25 0.50 0.00
an ellipse as `Selection` has it: True (10.0, 10.0, 90.0, 70.0)
nothing 0.0 0.0
open 2.0
a box with a hole 2 True
closed 3 True 14.1955
4 14.1955 True
5 14.1955 True
6 14.1955 True
7 14.1955 True
2 (0.0, 0.0, 9.0, 9.0)
3 False
16.000 19.500 18.882 15.500
dashes
   0.00 0.00 0.50 0.50 0.00 0.00 0.00
   0.00 0.00 0.50 0.50 0.50 0.50 0.00
   0.00 0.00 0.00 0.00 0.50 0.50 0.00
   0.00 0.00 0.00 0.00 0.00 0.00 0.00
   0.00 0.00 0.00 0.00 0.50 0.50 0.00
   0.00 0.00 0.00 0.00 0.00 0.00 0.00
no width 0.0
huge 38.0
0 a box is left, top, right, bottom
1 a box must be finite
2 a path must stay within 1e9 pixels of the corner
3 tolerance must be > 0, not 0.0
4 corner is 0 to 180 degrees, not 181.0
5 a path must stay within 1e9 pixels of the corner
6 start a curve with move_to first
7 start a curve with move_to first
8 a path must stay within 1e9 pixels of the corner
9 start a curve with move_to first
10 no line after node 0 of curve 1
11 no line after node 1 of curve 0
12 no line after node -1 of curve 0
13 share is 0 to 1, not 1.5
14 a path must stay within 1e9 pixels of the corner
15 a path without nodes has no bounds
16 a picture is at least 1 by 1
17 a path must stay within 1e9 pixels of the corner
18 a picture is at least 1 by 1
19 width is 0 to 1e9, not -1.0
20 width is 0 to 1e9, not nan
21 miter_limit must be >= 1, not 0.5
22 a dash must be finite and >= 0, not -1.0
23 a dash must be longer than 0
24 dash_offset must be finite, not inf
25 the dashes are too short for the path
26 width is 0 to 1e9, not inf
27 width is 0 to 1e9, not 1e+300
28 a path must stay within 1e9 pixels of the corner
29 a path must stay within 1e9 pixels of the corner
30 a path must stay within 1e9 pixels of the corner
31 a path must stay within 1e9 pixels of the corner
32 a path must stay within 1e9 pixels of the corner
lengths 1.7e+308
";

/// Vector layers are drawn with their colours and pens, alone and on a picture, and say what is
/// wrong.
#[test]
fn vector_layers_draw_paths_in_colour() -> io::Result<()> {
    let found = printed(
        "images-vectors",
        include_str!("../fixtures/images/vectors.byn"),
        &[],
    )?;
    assert_eq!(found, VECTORS);
    Ok(())
}

/// What `vectors.byn` prints.
const VECTORS: &str = "\
black by itself RGBA;16
   [  0   0   0 255]
   [  0   0   0 255]
   [  0   0   0 128]
   [0 0 0 0]
half clear RGBA;16
   [255   0   0 128]
   [255   0   0 128]
   [255   0   0  64]
   [0 0 0 0]
nothing RGBA;16
   [0 0 0 0]
   [0 0 0 0]
   [0 0 0 0]
   [0 0 0 0]
a pen RGBA;16
   [255 255 255 255]
   [255 255 255 255]
   [255 255 255 255]
   [0 0 0 0]
a pen that is half clear on blue RGBA;16
   [188 188 255 255]
   [188 188 255 255]
   [213 213 255 191]
   [255 255 255  64]
dashes RGBA;16
   [0 0 0 0]
   [255   0   0 255]
   [0 0 0 0]
   [255   0   0 255]
squares RGBA;16
   [255   0   0 128]
   [255   0   0 128]
   [255   0   0 128]
   [255   0   0 128]
on black RGB
   [255   0   0 255]
   [255   0   0 255]
   [255   0   0 255]
   [255   0   0 255]
by half RGB
   [188   0   0 255]
   [188   0   0 255]
   [188   0   0 255]
   [188   0   0 255]
times black RGB
   [  0   0   0 255]
   [  0   0   0 255]
   [  0   0   0 255]
   [  0   0   0 255]
a hole RGB
   [255 255 255 255]
   [  0   0   0 255]
   [255 255 255 255]
   [  0   0   0 255]
0 unknown color specifier: 'blurple'
1 unknown color specifier: ''
2 width is 0 to 1e9, not nan
3 a picture is at least 1 by 1
4 opacity is 0 to 1, not 1.5
";

/// What `outlines.byn` prints.
const OUTLINES: &str = "\
outlines: True
a box: [(10.0, 5.0), (32.0, 5.0), (32.0, 25.0), (10.0, 25.0)]
all of it: [(0.0, 0.0), (16.0, 0.0), (16.0, 12.0), (0.0, 12.0)]
nothing: 0
a pixel by half: 0
a pixel: 2.8284 1
two that touch by a corner: 1
less of one: 2
soft ring of 6.0: 2 4 0.90
hard ring of 6.0: 2 8 0.82
soft ring of 20.0: 2 4 0.70
hard ring of 20.0: 2 5 0.58
soft ring of 80.0: 2 6 0.74
hard ring of 80.0: 2 12 0.58
a star: 10 0.17
round it: 1.000
";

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
on the last side: 2.000 2.000 2.000
";
