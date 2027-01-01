//! `images.selections` and the files behind it (roadmap 4.8.13): each operation against what
//! `SciPy` and scikit-image give, and a program that uses them.

use super::images::{page_holds, printed};
use super::images_maths::printed_beside;
use std::io;

/// Selections by shape and by colour, and what changes them, equal what `select.py` worked out with
/// `SciPy` and scikit-image, and small shapes cover what a pencil says.
#[test]
fn selections_follow_their_definitions() -> io::Result<()> {
    let found = printed_beside(
        "images-select",
        include_str!("../fixtures/images/select.byn"),
        &[
            (
                "images_alike.byn",
                include_str!("../../library/images_alike.byn"),
            ),
            (
                "images_select.byn",
                include_str!("../../library/images_select.byn"),
            ),
            (
                "images_masks.byn",
                include_str!("../../library/images_masks.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_distinct.byn",
                include_str!("../../library/images_distinct.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            ("raster.byn", include_str!("../../library/raster.byn")),
        ],
        &[
            "select_soft.npy",
            "select_masks.npy",
            "select_colors.npy",
            "select_alike.npy",
        ],
    )?;
    assert_eq!(found, SELECT);
    Ok(())
}

/// What `select.byn` prints.
const SELECT: &str = "\
feather: equal
feather, goes on: equal
grow by 1: equal
grow by 4.3: equal
shrink by 4.3: equal
shrink, goes on: equal
border of 3: equal
without holes: equal
ellipse: equal
alike: equal
the very same colour: 1.0
connected: equal
by corners too: equal
a full one stays full: equal
nothing by nothing: equal
farther than the picture: equal
shrunk to nothing: equal
twice inverted: equal
joined with itself: equal
less itself: equal
sharp twice: equal
moved by nothing: equal
a full one goes on: equal
uneven, near: True moved: True
the same again: True, another seed: True
(0, 5) (1, 1) (3, 40) True
only the clear ones: equal
nor those: equal
from outside: equal
a large one from above: equal
and from below: equal
a large one from above: equal
and from below: equal
grown in small pictures, wrong: 0
box
[[0.    0.    0.    0.   ]
 [0.5   1.    1.    0.25 ]
 [0.25  0.5   0.5   0.125]]
triangle
[[1.  1.  0.5]
 [1.  0.5 0. ]
 [0.5 0.  0. ]]
reaching past the edges
[[1.  0.5]
 [1.  0.5]]
beside the picture: 0.0
two points: 0.0
circle: 3.14159
round corners: 3114.16 of 3114.16
";

/// What `alike.byn` prints.
const ALIKE: &str = "\
617738 selected, 0 wrong
quick answers mostly: True wrong: 0
greys mixed wrongly: 0
";

/// Selecting by colour in a picture of bytes, by a table or not, selects the pixels it selects in
/// the same picture of floats. The quick way to compare two colours never says anything else than
/// CIEDE2000, and grey pictures are mixed as the same pictures in floats are.
#[test]
fn bytes_are_as_alike_as_floats() -> io::Result<()> {
    let found = printed_beside(
        "images-alike",
        include_str!("../fixtures/images/alike.byn"),
        &[
            (
                "images_alike.byn",
                include_str!("../../library/images_alike.byn"),
            ),
            (
                "images_colors.byn",
                include_str!("../../library/images_colors.byn"),
            ),
            (
                "images_distinct.byn",
                include_str!("../../library/images_distinct.byn"),
            ),
            (
                "images_select.byn",
                include_str!("../../library/images_select.byn"),
            ),
            (
                "images_tables.byn",
                include_str!("../../library/images_tables.byn"),
            ),
            ("raster.byn", include_str!("../../library/raster.byn")),
        ],
        &[],
    )?;
    assert_eq!(found, ALIKE);
    Ok(())
}

/// Every way that the scissors find costs what `SciPy`'s `dijkstra` says the cheapest one costs,
/// and a circle in noise is followed to within a pixel or so.
#[test]
fn scissors_find_the_cheapest_way() -> io::Result<()> {
    let found = printed_beside(
        "images-scissors",
        include_str!("../fixtures/images/scissors.byn"),
        &[(
            "images_scissors.byn",
            include_str!("../../library/images_scissors.byn"),
        )],
        &["scissors_in.npy", "scissors_costs.npy"],
    )?;
    assert_eq!(found, SCISSORS);
    Ok(())
}

/// What `scissors.byn` prints.
const SCISSORS: &str = "\
blur 0.0: 0 ways of another cost, 0 broken
blur 0.7: 0 ways of another cost, 0 broken
blur 1.5: 0 ways of another cost, 0 broken
at most 1.31 pixels off the circle
through a flat picture: 9 pixels, and from a place to itself: 1
";

/// Foreground select gives what `SciPy`'s direct solver finds for the matrix of the paper, and
/// comes near the shares that the picture was made with.
#[test]
fn foreground_select_solves_the_papers_equations() -> io::Result<()> {
    let found = printed_beside(
        "images-matting",
        include_str!("../fixtures/images/matting.byn"),
        &[(
            "images_matting.byn",
            include_str!("../../library/images_matting.byn"),
        )],
        &[
            "matting_in.npy",
            "matting_shares.npy",
            "matting_few_52.npy",
            "matting_few_67.npy",
        ],
    )?;
    assert_eq!(found, MATTING);
    Ok(())
}

/// What `matting.byn` prints.
const MATTING: &str = "\
from the direct solution: equal to 0.001
from the shares it was made with: 0.06
few marks: equal to 0.002
few marks: equal to 0.002
";

/// Selections as a program makes, joins, changes and uses them, on pictures small enough to work
/// out by hand, and every error.
#[test]
fn selections_limit_filters_and_layers() -> io::Result<()> {
    let found = printed(
        "images-selections",
        include_str!("../fixtures/images/selections.byn"),
        &[],
    )?;
    assert_eq!(found, SELECTIONS);
    Ok(())
}

/// Shrinking keeps the middles of thin parts when it is told to: of a leg, of a line of one pixel
/// and of a long point, and nothing of the sides of a wide part or of its corners.
#[test]
fn shrinking_keeps_the_middles_of_thin_parts() -> io::Result<()> {
    let found = printed(
        "images-thin",
        include_str!("../fixtures/images/thin.byn"),
        &[],
    )?;
    assert_eq!(found, THIN);
    Ok(())
}

/// What `thin.byn` prints.
const THIN: &str = "\
shrunk
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ......#############.....................
   ......#############.....................
   ......############......................
   ......############......................
   ......############......................
   ......############......................
   ......############......................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
with thin parts
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   .......................##############...
   ......#############.....#############...
   ......#############.....................
   ......############......................
   ......############......................
   ......############......................
   ......############......................
   ......############......................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
   ........................................
a wide part: True
a corner: True
a long point: False (8, 23, 71, 27)
a line: (10, 20, 60, 21)
a faint line: 0.75
at the edge, continues False (3, 3, 77, 7)
at the edge, continues True (0, 0, 80, 3)
nothing: 0.0
by nothing: True
";

/// What `selections.byn` prints.
const SELECTIONS: &str = "\
rectangle:
   0.25 1 1 0 0
round:
   0.893 0.893
ellipse:
   0.785 0.785
   0.785 0.785
polygon:
   0.25 0.75
a line:
   0 0
by name:
   1 1 0 1 0
   0 0 1 0 1
by place:
   0 0 1 0 1
   1 1 0 0 0
near it:
   1 1 1 1 1
   1 1 1 0 1
the wand:
   1 1 0 0 0
   0 0 0 0 0
the wand, elsewhere:
   0 0 0 0 0
   0 0 0 0 1
over corners:
   1 1 0 1 0
   0 0 1 0 1
clear, not asked for:
   0 0 0 0 0
   0 0 0 0 0
clear:
   0 0 0 0 0
   0 0 0 1 0
clear, by the wand:
   0 0 0 0 0
   0 0 0 1 0
from a file:
   0.4 1 1 0 0
size (5, 1) mode L;F
scissors: inside 1.0 outside 0.0 0.0 in all 277.5 of 260
cut out:
   1 0.875 0.75 0.625 0.5 0.375 0.25 0.125 0
   1 0.875 0.75 0.625 0.5 0.375 0.25 0.125 0
   1 0.875 0.75 0.625 0.5 0.375 0.25 0.125 0
of one colour:
   1 0.745 0.695 0.591 0.5 0.409 0.305 0.255 0
   1 0.745 0.695 0.591 0.5 0.409 0.305 0.255 0
   1 0.745 0.695 0.591 0.5 0.409 0.305 0.255 0
or:
   1 1 1 0 0
and:
   0.25 1 0.5 0 0
less:
   0 0 0.5 0 0
not:
   0.75 0 0 1 1
grown:
   1 1 1 1 0 0 0
shrunk:
   0 0 0 0 0 0 0
shrunk, continues:
   1 1 0 0 0 0 0
border, continues:
   0 0 1 1 0 0 0
feathered:
   0.995 0.941 0.699 0.301 0.0586 0.00457 0.000134
feathered, sharp again:
   1 1 1 0 0 0 0
by nothing:
   1 1 1 0 0 0 0
hole 0.0 1.0
L [188 255   0]
RGBA [188 255   0]
RGB;16 [188 255   0]
RGB;F [188 255   0]
kept to the bit True replaced 1.0
into clear [255   0   0 128]
out to clear [255   0   0 128]
normal [198 255 100]
screen [159 198 100]
whole [198 198 198]
odd samples, black:
   1 1 0 1 0 1
odd sample 1 True
odd sample 2 True
odd sample 3 True
odd sample 4 True
odd sample 5 True
scissors along odd samples 0.0
a huge box:
   1 1 1 1 1 1
a huge ellipse:
   1 1 1
beside it:
   0 0 0
no box:
   0 0 0
one pixel True (1, 1)
kept 0.0
0 a picture is at least 1 by 1
1 a box is left, top, right, bottom
2 a box must be finite
3 radius is 0 to 10000, not -1.0
4 a point must be finite
5 unknown color specifier: 'blurple'
6 threshold must be >= 0, not -1.0
7 no pixel at (4, 0)
8 no pixel at (0, -1)
9 a selection holds 0 to 1, not 1.5
10 radius is 0 to 10000, not 1000000000.0
11 radius is 0 to 10000, not -0.5
12 radius is 0 to 10000, not -0.5
13 radius is 0 to 10000, not -0.5
14 selections do not match
15 images and selection do not match
16 images and selection do not match
17 an outline takes at least 3 points
18 no pixel at (4, 0)
19 scale is 0 to 100, not -1.0
20 images and selection do not match
21 the pixel at (0, 0) is marked as both
22 mark some pixels inside and some outside
23 the picture is at least 3 by 3
";

/// Each program of the page on selections prints what the page says.
#[test]
fn the_page_on_selections_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-selections",
        include_str!("../../../../docs/reference/image-selections.md"),
        7,
    )
}
