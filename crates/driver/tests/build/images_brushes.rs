//! `images.brushes`, the files behind it, `images.fills` and `images.resources` (roadmap 4.8.16).

use super::images::page_holds;
use super::images_maths::printed_beside;
use std::io;

/// Marks and lines cover the areas that formulas give, and a stroke has its marks where the
/// spacing, the jitter and the dynamics put them.
#[test]
fn marks_and_strokes_are_where_they_should_be() -> io::Result<()> {
    let found = printed_beside(
        "images-brushes",
        include_str!("../fixtures/images/brushes.byn"),
        &[
            (
                "images_brushes_dabs.byn",
                include_str!("../../library/images_brushes_dabs.byn"),
            ),
            (
                "images_brushes_strokes.byn",
                include_str!("../../library/images_brushes_strokes.byn"),
            ),
            (
                "images_checks.byn",
                include_str!("../../library/images_checks.byn"),
            ),
        ],
        &[],
    )?;
    assert_eq!(found, MARKS);
    Ok(())
}

/// `images.brushes` paints and erases along paths and pens on every kind of picture, and refuses
/// settings that make no sense.
#[test]
fn brushes_paint_and_erase_every_kind_of_picture() -> io::Result<()> {
    let found = printed_beside(
        "images-painting",
        include_str!("../fixtures/images/painting.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, PAINTING);
    Ok(())
}

/// Gradients have the colours that Chromium and `NumPy` give them, patterns repeat from their
/// offset, and a fill keeps to its selection.
#[test]
fn fills_have_the_right_colours() -> io::Result<()> {
    let found = printed_beside(
        "images-fills",
        include_str!("../fixtures/images/fills.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, FILLS);
    Ok(())
}

/// Palettes, gradients and patterns are read as their published formats say, and a damaged file is
/// an error that names what is wrong.
#[test]
fn resources_are_read_from_their_files() -> io::Result<()> {
    let found = printed_beside(
        "images-resources",
        include_str!("../fixtures/images/resources.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, RESOURCES);
    Ok(())
}

/// A palette or a brush that is saved gives the same when it is read again, and what a file cannot
/// hold is refused.
#[test]
fn saved_resources_are_read_again() -> io::Result<()> {
    let found = printed_beside(
        "images-saved-resources",
        include_str!("../fixtures/images/saved_resources.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, SAVED);
    Ok(())
}

/// Marks of pictures cover what they should at every size, take turns or are chosen, and brush
/// files are read as their published formats say.
#[test]
fn stamps_leave_their_pictures() -> io::Result<()> {
    let found = printed_beside(
        "images-stamps",
        include_str!("../fixtures/images/stamps.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, STAMPS);
    Ok(())
}

/// Copies of a path are where geometry puts them, and patterns painted along them are symmetric.
#[test]
fn copies_of_a_path_make_patterns() -> io::Result<()> {
    let found = printed_beside(
        "images-symmetry",
        include_str!("../fixtures/images/symmetry.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, COPIED);
    Ok(())
}

/// Each program of the reference pages prints what the page says.
#[test]
fn the_brushes_pages_print_what_they_say() -> io::Result<()> {
    page_holds(
        "image-brushes",
        include_str!("../../../../docs/reference/image-brushes.md"),
        6,
    )?;
    page_holds(
        "image-fills",
        include_str!("../../../../docs/reference/image-fills.md"),
        4,
    )?;
    page_holds(
        "image-resources",
        include_str!("../../../../docs/reference/image-resources.md"),
        4,
    )
}

/// What `brushes.byn` prints.
const MARKS: &str = "\
areas over those of the formula
1: round 1.083, soft 1.112, flat 1.206, square 1.084, diamond 1.165
3.3: round 1.008, soft 1.000, flat 1.019, square 1.008, diamond 1.015
20: round 1.000, soft 1.000, flat 1.001, square 1.000, diamond 1.000
[1000, 1000, 981, 564, 75, 0]
[1000, 1000, 983, 576, 84, 0]
[1000, 1000, 926, 376, 0, 0]
strokes
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
[0, 59, 100, 100, 100, 100, 100, 100, 100, 59, 0]
[0, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0]
[0, 59, 100, 100, 100, 100, 100, 100, 100, 59, 0]
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
[0, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0]
[0, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0]
[0, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0]
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
0.3 at 10: 0.300
0.3 at 10.3: 0.300
0.3 at 10.5: 0.300
1 at 10: 1.000
1 at 10.3: 1.000
1 at 10.5: 1.000
2.6 at 10: 2.600
2.6 at 10.3: 2.600
2.6 at 10.5: 2.600
9 at 10: 8.998
9 at 10.3: 8.998
9 at 10.5: 8.998
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
[0, 5, 20, 31, 31, 31, 31, 31, 20, 5, 0]
[0, 14, 26, 34, 37, 37, 37, 34, 26, 14, 0]
[0, 5, 20, 31, 31, 31, 31, 31, 20, 5, 0]
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
the fast way and the slow one are equal True
marks
plain
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (16.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
size by pressure
  (0.00, 0.00) radius 0.50, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (0.80, 0.00) radius 0.68, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (1.89, 0.00) radius 0.92, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (3.37, 0.00) radius 1.26, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (5.38, 0.00) radius 1.71, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.12, 0.00) radius 2.33, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (11.84, 0.00) radius 3.16, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (16.90, 0.00) radius 4.30, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 3.79) radius 4.05, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
opacity by speed
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 0.50 by 1.00
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 0.60 by 1.00
  (16.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 0.70 by 1.00
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 0.82 by 1.00
angle by direction
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (16.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 1.57, hard 1.00, 1.00 by 1.00
aspect by tilt
  (0.00, 0.00) radius 5.00, aspect 0.01, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 0.20, angle 0.00, hard 1.00, 1.00 by 1.00
  (16.00, 0.00) radius 5.00, aspect 0.40, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
size by fade
  (0.00, 0.00) radius 2.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (3.20, 0.00) radius 2.48, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (7.17, 0.00) radius 3.08, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (12.09, 0.00) radius 3.81, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (18.19, 0.00) radius 4.73, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 5.76) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
hardness at random
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 0.30, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 0.03, 1.00 by 1.00
  (16.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 0.75, 1.00 by 1.00
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 0.00, hard 0.17, 1.00 by 1.00
flow by pressure
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 0.10
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 0.46
  (16.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 0.82
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 0.80
spacing by fade
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 2.40) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
jitter by fade
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.47, 0.09) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (18.16, 0.73) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.06, 6.59) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
another seed
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (6.98, -0.45) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (16.19, -1.42) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (21.37, 2.40) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
airbrush [50, 50, 50, 50, 50, 88, 125, 150, 162, 200, 200, 200]
without [50, 150]
a dot 1 nothing 0
[0, 0, 50, 100, 75, 50]
the stroke has more than a million marks
";

/// What `painting.byn` prints.
const PAINTING: &str = "\
against the pen of a path
0.12, 0.993
0.05, 0.993
0.22, 0.997
0.05, 0.999
0.14, 0.999
0.04, 1.000
two curves are two strokes
0.0
0.0
True
0.0
0.0
paint and eraser
L L [75, 122, 141, 122, 75] LA [234, 123, 51, 123, 234]
LA LA [75, 122, 141, 122, 75] LA [234, 123, 51, 123, 234]
RGB RGB [92, 67, 42, 67, 92] RGBA [234, 123, 51, 123, 234]
RGBA RGBA [92, 67, 42, 67, 92] RGBA [234, 123, 51, 123, 234]
I;16 I;16 [75, 122, 141, 122, 75] LA;16 [234, 123, 51, 123, 234]
LA;16 LA;16 [75, 122, 141, 122, 75] LA;16 [234, 123, 51, 123, 234]
RGB;16 RGB;16 [92, 67, 42, 67, 92] RGBA;16 [234, 123, 51, 123, 234]
RGBA;16 RGBA;16 [92, 67, 42, 67, 92] RGBA;16 [234, 123, 51, 123, 234]
L;F L;F [75, 122, 141, 122, 75] LA;F [234, 123, 51, 123, 234]
LA;F LA;F [75, 122, 141, 122, 75] LA;F [234, 123, 51, 123, 234]
RGB;F RGB;F [92, 67, 42, 67, 92] RGBA;F [234, 123, 51, 123, 234]
RGBA;F RGBA;F [92, 67, 42, 67, 92] RGBA;F [234, 123, 51, 123, 234]
True
[0. 1. 1. 1. 0.] True
what a brush refuses
size is 0 to 1e+09, not -1.0
size is 0 to 1e+09, not nan
hardness is 0 to 1, not 1.5
aspect must be above 0
angle must be finite, not inf
spacing must be finite and >= 0, not -0.1
jitter is 0 to 1e+09, not nan
opacity is 0 to 1, not 2.0
flow is 0 to 1, not -0.5
full must be above 0, not 0.0
a curve needs a point
the places on a curve must be finite, the values 0 to 1e9
the points of a curve go from left to right
a path must stay within 1e9 pixels of the corner
a touch must be finite
size is 0 to 1e+09, not 10000000000.0
the stroke has more than a million marks
a picture has at least one pixel, not 0 by 4
a path must stay within 1e9 pixels of the corner
unknown color specifier: 'no colour'
";

/// What `fills.byn` prints.
const FILLS: &str = "\
gradients
linear [  0   0   0  15 174 255 255 255]
linear [188 237 153  15 174 251 167   5]
linear [188  25 181  15 174   5 167 251]
radial [255 246 154 154 246 255 255 255]
radial [162 246 154 154 246 162  30 205]
radial [173 246 154 154 246 173  30 205]
square [255 237 153 153 216 255 255 255]
square [188 237 153 153 216 230 167   5]
square [ 95 237 153 153 216  35 167 251]
conic [155 159 171 215 228 232 233 234]
conic [155 159 171 215 228 232 233 234]
conic [155 159 171 215 228 232 233 234]
spiral [ 25 167 238 194  26 196  62 226]
spiral [ 25 167 238 194  26 196  62 226]
spiral [ 25 167 238 194  26 196  62 226]
[[255   0   0 191]
 [255   0   0  64]
 [  0 255   0  64]
 [  0 255   0 191]]
[[0.        0.5019608 0.5019608 1.       ]
 [0.        0.5019608 0.5019608 1.       ]]
far away
[0 0] [0 0] [0 0] [0 0] 
[0 0] [0 0] [0 0] [0 0] 
[0 0] [0 0] [0 0] [0 0] 
[128 128] [128 128] [0 0] [0 0] 
patterns
[[1 2 3 1 2 3 1]
 [4 5 6 4 5 6 4]
 [1 2 3 1 2 3 1]]
[[3 1 2]]
[[5 6 4 5 6 4 5]
 [2 3 1 2 3 1 2]
 [5 6 4 5 6 4 5]] I;16
[[  0   0   0   0   0   0   0]
 [  0 255 255 188   0   0   0]
 [  0   0   0   0   0   0   0]]
what is refused
a gradient needs a stop
a stop is from 0 to 1, not 1.5
a stop is from 0 to 1, not nan
stops go from the start to the end
unknown color specifier: 'no colour'
a gradient ends elsewhere than it starts
a gradient must be finite
a picture has at least one pixel, not 0 by 5
images do not match
";

/// What `saved_resources.byn` prints.
const SAVED: &str = "\
True
[('#ffa500', '1 2 3'), ('#010203', '#')]
L L True 0.4
RGBA RGBA True 0.4
turns [True, True] 1.25 0 []
random [True, True] 1.25 1 [False]
pressure [True, True] 1.25 1 [True]
velocity [True, True] 1.25 1 [False]
angular [True, True] 1.25 1 [False]
a .gbr file holds one picture, not 2: name it .gih
a brush file ends in .gbr or .gih
a brush needs a picture
a brush file cannot choose its pictures in this way
a brush file chooses its pictures by one thing, not by several
spacing is 0 to 1000 widths, not -0.5
a name is one line, not 'Two\\nlines'
a colour of a palette lets nothing through, and '#12345678' does
a name is one line, not 'a\\nb'
a palette has 0 to 255 columns, not 256
";

/// What `resources.byn` prints.
const RESOURCES: &str = "\
palettes
#010203 <sea  blue>
#ff0010 <>
read
#090807 <old>
read
read
the file does not start with GIMP Palette
the file does not start with GIMP Palette
a palette line needs three numbers
a colour goes from 0 to 255, not 256
a colour goes from 0 to 255, not -2
'b' is no whole number
'Columns:' is no whole number
gradients
0.000 #ffffffff, 0.250 #ff8080ff, 1.000 #ff0000ff, 3
0.000 #ffffffff, 0.250 #ffffffff, 0.250 #ff0000ff, 1.000 #ff0000ff, 4
0.000 #000080ff, 0.250 #806c40ff, 1.000 #ffd700ff, 3
0.000 #00008000, 0.250 #00008000, 0.250 #ffd70000, 1.000 #ffd70000, 4
0.000 #ffffffff, 0.031 #f7f7f7f7, 0.062 #efefefef, 0.094 #e7e7e7e7, 0.125 #dfdfdfdf, \
0.156 #d7d7d7d7, 33
0.000 #ffffffff, 0.100 #ff8080ff, 0.500 #ff0000ff, 0.500 #ff0000ff, 0.600 #ff8080ff, \
1.000 #ffffffff, 6
'' is no whole number
'' is no whole number
'x' is no whole number
a gradient does not have the pieces it promises
a piece of a gradient has 13 or 15 numbers
a piece of a gradient has 13 or 15 numbers
a gradient whose pieces are curved is not built yet
a gradient that runs through hues is not built yet
a gradient has a colour of unknown kind
'nan' is no number
the pieces of a gradient must follow each other from 0 to 1
the pieces of a gradient must follow each other from 0 to 1
'nan' is no number
a gradient has a colour of unknown kind
a gradient has a colour of unknown kind
'nan' is no number
'1e999' is no number
patterns
L [[1 2 3]
 [4 5 6]]
a damaged file
not a pattern file
not a pattern file
a damaged file
a pattern file of an unknown version
a picture of too many pixels
a damaged file
No such file or directory
tables
[3.0, 3.0, 3.0] [255, 0, 0, 255] [102, 100, 40, 255]
[2.0, 2.0, 2.0] [255, 0, 0, 255] [102, 100, 40, 255]
the file is no .cube file
the file is no .cube file
not 2 by 2 by 2 colours
not 2 by 2 by 2 colours
a colour has 3 numbers, not 2
a table has 2 to 255 along each side
a table has 2 to 255 along each side
a table has 2 to 255 along each side
x is no number
1e999 is no number
LUT_1D_SIZE in a .cube file is not built yet
a table for colours beyond 0 to 1 is not built yet
a table for colours beyond 0 to 1 is not built yet
a table for colours beyond 0 to 1 is not built yet
No such file or directory
";

/// What `stamps.byn` prints.
const STAMPS: &str = "\
one mark
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 100, 40, 20, 0, 0, 0]
[0, 0, 60, 0, 80, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 50, 20, 10, 0, 0, 0]
[0, 0, 30, 0, 40, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 1, 7, 10, 2, 0, 0]
[0, 0, 6, 44, 66, 10, 0, 0]
[0, 0, 2, 19, 36, 6, 0, 0]
[0, 0, 8, 47, 23, 3, 0, 0]
[0, 0, 1, 8, 3, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
what a mark covers, over what it should
1.074 1.078 1.009 1.011 1.001 1.000 0.997 1.000 1.000 1.000 1.000 1.000 
several
[0.2 0.4 1.  0.2 0.4 1.  0.2 0.4 1.  0.2]
[1. 1. 1. 1. 1. 1. 1. 1. 1. 1.]
[0.2 0.2 0.2 0.2 0.2 0.2 1.  0.2 1.  0.4]
colours
[[255   0   0 255]
 [  0   0 255 128]
 [  0   0   0   0]
 [  0   0   0   0]
 [  0   0   0   0]]
[[255   0   0 255]
 [255   0   0 255]
 [255   0   0 255]
 [  0   0 255 128]
 [  0   0   0   0]]
RGBA
files
1 0.5 [  4   5 122] 0
2 0.5 [  4   5 122] 0
2 0.5 [  4   5 122] 1
2 0.5 [  4   5 122] 1
2 0.5 [  4   5 122] 1
2 0.5 [  4   5 122] 1
a brush that chooses its pictures in this way is not built yet
a brush that chooses its pictures in this way is not built yet
damaged brush file
a damaged file
a damaged file
a brush file of an unknown version
damaged brush file
a picture of too many pixels
not a brush file
'x' is no whole number
a brush needs a picture
directions
1 1 2 3 4 1 
a stamp too small to see
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0]
what a stamp refuses
a stamp needs a picture
size is 0 to 1e+09, not -1.0
opacity is 0 to 1, not 1.5
the pictures of a stamp are all grey, or none is
";

/// What `symmetry.byn` prints.
const COPIED: &str = "\
mirrored
12,3 to 18,7; 8,3 to 2,7
12,3 to 18,7; 12,17 to 18,13
12,3 to 18,7; 8,3 to 2,7; 12,17 to 18,13; 8,17 to 2,13
turned
12,3 to 18,7; 17,12 to 13,18; 8,17 to 2,13; 3,8 to 7,2
12,3 to 18,7; 8,3 to 2,7; 8,17 to 2,13; 12,17 to 18,13
tiled
12,3 to 18,7; 32,3 to 38,7; 27,13 to 33,17; 47,13 to 53,17; 22,23 to 28,27; 42,23 to 48,27
True True
True
what is refused
a mirror needs its x or its y
a path must stay within 1e9 pixels of the corner
there are 1 to 10,000 copies, not 0
there are 1 to 10,000 copies, not 10001
more than 100,000 copies
a shift needs a step to the right
";
