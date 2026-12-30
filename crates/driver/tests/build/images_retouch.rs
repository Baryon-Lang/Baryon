//! `images.retouch` (roadmap 4.8.17): clone and the other tools that repair a picture.

use super::images::page_holds;
use super::images_maths::printed_beside;
use std::io;

/// Parts of a picture are copied to the places that numbers worked out apart give, and what makes
/// no sense is refused.
#[test]
fn parts_are_copied_where_they_belong() -> io::Result<()> {
    let found = printed_beside(
        "images-retouch",
        include_str!("../fixtures/images/retouch.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, CLONED);
    Ok(())
}

/// A clone gives what a layer that holds the copy gives, between pictures of every depth.
#[test]
fn a_clone_is_a_layer_of_the_copy() -> io::Result<()> {
    let found = printed_beside(
        "images-clone-layer",
        include_str!("../fixtures/images/clone_layer.byn"),
        &[],
        &[],
    )?;
    let expected = "\
RGB True
RGBA True
L True
LA True
RGB;16 True
LA;16 True
RGBA;F True
L;F True
";
    assert_eq!(found, expected);
    Ok(())
}

/// A healed copy meets its surroundings: what is added to it is the mean of its neighbours at every
/// pixel, and a copy that is only darker leaves no trace.
#[test]
fn a_healed_copy_leaves_no_seam() -> io::Result<()> {
    let found = printed_beside(
        "images-heal",
        include_str!("../fixtures/images/heal.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, HEALED);
    Ok(())
}

/// Smudging takes the shares worked out by hand at each step, and light goes by stops.
#[test]
fn colour_is_dragged_and_light_goes_by_stops() -> io::Result<()> {
    let found = printed_beside(
        "images-smudge",
        include_str!("../fixtures/images/smudge.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, SMUDGED);
    Ok(())
}

/// Each pixel of a warped picture comes from where the rule says, no part folds over another, what
/// is beyond the brush stays, and an editor makes of the pieces of a stroke what the whole would.
#[test]
fn a_picture_is_pushed_grown_and_turned() -> io::Result<()> {
    let found = printed_beside(
        "images-warp",
        include_str!("../fixtures/images/warp.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, WARPED);
    Ok(())
}

/// A mark changes the same pixels whether they are looked for in a narrow box or a wide one, and a
/// selection holds only numbers from 0 to 1.
#[test]
fn marks_stay_in_their_boxes() -> io::Result<()> {
    let found = printed_beside(
        "images-stroke-boxes",
        include_str!("../fixtures/images/stroke_boxes.byn"),
        &[],
        &[],
    )?;
    let expected = "\
True True
a selection holds 0 to 1, not nan
a selection holds 0 to 1, not -0.25
a selection holds 0 to 1, not 1.5
";
    assert_eq!(found, expected);
    Ok(())
}

/// `dodge` gives the nearest sample to its definition in every depth, with and without tables, and
/// `getcolors` counts each grey.
#[test]
fn dodge_follows_its_definition() -> io::Result<()> {
    let found = printed_beside(
        "images-dodge-light",
        include_str!("../fixtures/images/dodge_light.byn"),
        &[],
        &[],
    )?;
    let expected = "\
5834752 0
nan
256 True
True [(8192, [0]), (8192, [1])]
";
    assert_eq!(found, expected);
    Ok(())
}

/// What lies in a cage goes where its corners go: stretched, moved, dented as numbers worked out
/// apart say, in every mode, and the rest of the picture stays.
#[test]
fn a_cage_takes_its_inside_along() -> io::Result<()> {
    let found = printed_beside(
        "images-cage",
        include_str!("../fixtures/images/cage.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, CAGED);
    Ok(())
}

/// Only the box that a mark can reach changes, and it changes as if the whole picture were worked
/// on.
#[test]
fn a_mark_changes_only_its_box() -> io::Result<()> {
    let found = printed_beside(
        "images-boxes",
        include_str!("../fixtures/images/boxes.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, BOXES);
    Ok(())
}

/// Each program of the reference pages prints what the page says.
#[test]
fn the_retouch_pages_print_what_they_say() -> io::Result<()> {
    page_holds(
        "image-retouch",
        include_str!("../../../../docs/reference/image-retouch.md"),
        7,
    )?;
    page_holds(
        "image-symmetry",
        include_str!("../../../../docs/reference/image-symmetry.md"),
        3,
    )
}

/// What `retouch.byn` prints.
const CLONED: &str = "\
clone
[[ 0  1  2  3 10 11 12 13]
 [10 11 12 13 20 21 22 23]
 [20 21 22 23 30 31 32 33]
 [30 31 32 33 34 35 36 37]]
[ 20  21  22  23  24 200 250  27]
plane
(25.418, 30.182) (41.274, 15.016) (58.569, 52.509) (0.000, 0.000) 
(25.418, 30.182) (41.274, 15.016) (58.569, 52.509) (0.000, 0.000) 
(25.000, 30.000) (35.000, 18.000) (45.000, 48.000) (15.000, 8.000) 
what is refused
a plane has 4 corners, not 3
the corners of a plane go around it once, each a real corner
the corners of a plane go around it once, each a real corner
a place must be finite
a place lies beyond the horizon of the plane
a place must be finite
images and selection do not match
";

/// What `heal.byn` prints.
const HEALED: &str = "\
away from the mean of the neighbours, at most
True True
a darker copy of the same
True
True
without a rim, and with nothing to do
True
True
True
RGB
images and selection do not match
";

/// What `smudge.byn` prints.
const SMUDGED: &str = "\
smudge
[65535 65535 65535 65535 65535 65535 65535 65535 65535 65535     0     0]
[65535 65535 65535 61793 55541 48192 40705 33639 18173  5552     0     0]
[65535 65535 65535     0     0     0     0     0     0     0     0     0]
0.0
[[255   0   0 255]
 [255   0   0 255]
 [255   0   0 255]
 [255   0   0 223]
 [255   0   0 128]
 [255   0   0  32]
 [  0   0   0   0]
 [  0   0   0   0]]
dodge
[0.         0.28538418 0.55235213 0.81932014 1.0862881  1.353256  ]
[0.         0.2500228  0.44444636 0.62609327 0.80799717 1.        ]
[0.         0.22587627 0.46928012 0.69415206 0.8759348  1.        ]
[0.         0.20334637 0.42518783 0.68015105 0.9834818  1.353256  ]
[0.         0.13603416 0.28586486 0.6        0.8        1.        ]
what is refused
rate is 0 to 1, not -0.1
rate is 0 to 1, not 1.1
rate is 0 to 1, not nan
a path must stay within 1e9 pixels of the corner
stops is -20 to 20, not nan
stops is -20 to 20, not 21.0
images and selection do not match
";

/// What `boxes.byn` prints: a mode, a pen, a call, a sum of the result and the pixels that changed.
const BOXES: &str = "\
RGB 0 paint 1876641.9873 1001
RGB 0 erase 1833188.1206 1006
RGB 0 smudge 1879097.7807 980
RGB 0 clone 1869198.2896 1006
RGB 0 plane 1869033.9130 1007
RGB 0 heal 1870579.6303 1005
RGB 0 dodge 1876918.5711 974
RGB 0 layer 1873831.9400 832
RGB 1 paint 1906487.5408 3931
RGB 1 erase 1716157.2662 3958
RGB 1 smudge 1888847.4203 3952
RGB 1 clone 1870714.1459 3416
RGB 1 plane 1872704.8789 3365
RGB 1 heal 1864981.2580 3403
RGB 1 dodge 1907856.9157 3864
RGB 1 layer 1894825.4850 3325
RGB 2 paint 1867766.0380 0
RGB 2 erase 1867766.0380 0
RGB 2 smudge 1867766.0380 0
RGB 2 clone 1867766.0380 0
RGB 2 plane 1867766.0380 0
RGB 2 heal 1867766.0380 0
RGB 2 dodge 1867766.0380 0
RGB 2 layer 1867766.0380 0
RGB fill 1981718.1456 14488
LA;16 0 paint 1476686.8885 1025
LA;16 0 erase 1438332.3726 908
LA;16 0 smudge 1433303.0849 1310
LA;16 0 clone 1463639.1207 1025
LA;16 0 plane 1462808.2456 1025
LA;16 0 heal 1463997.2207 903
LA;16 0 dodge 1464497.2476 1025
LA;16 0 layer 1462053.8678 905
LA;16 1 paint 1553488.8188 4000
LA;16 1 erase 1386122.2173 3532
LA;16 1 smudge 1351629.4318 5273
LA;16 1 clone 1489976.0326 3470
LA;16 1 plane 1487773.5630 3416
LA;16 1 heal 1483978.0538 3047
LA;16 1 dodge 1500146.7708 3993
LA;16 1 layer 1489476.2806 3530
LA;16 2 paint 1453799.6251 0
LA;16 2 erase 1453799.6251 0
LA;16 2 smudge 1453799.6251 0
LA;16 2 clone 1453799.6251 0
LA;16 2 plane 1453799.6251 0
LA;16 2 heal 1453799.6251 0
LA;16 2 dodge 1453799.6251 0
LA;16 2 layer 1453799.6251 0
LA;16 fill 1486282.7057 12886
RGBA;F 0 paint 1469126.3355 1025
RGBA;F 0 erase 1435813.1217 909
RGBA;F 0 smudge 1438256.4097 1310
RGBA;F 0 clone 1463659.5560 1025
RGBA;F 0 plane 1462543.0973 1025
RGBA;F 0 heal 1465577.8444 903
RGBA;F 0 dodge 1462119.8532 1025
RGBA;F 0 layer 1457345.2516 909
RGBA;F 1 paint 1528772.9565 4006
RGBA;F 1 erase 1383602.9588 3542
RGBA;F 1 smudge 1373836.8536 5281
RGBA;F 1 clone 1494881.8457 3476
RGBA;F 1 plane 1492004.3152 3423
RGBA;F 1 heal 1488527.9257 3054
RGBA;F 1 dodge 1498436.6859 4005
RGBA;F 1 layer 1478352.9174 3542
RGBA;F 2 paint 1451280.3701 0
RGBA;F 2 erase 1451280.3701 0
RGBA;F 2 smudge 1451280.3701 0
RGBA;F 2 clone 1451280.3701 0
RGBA;F 2 plane 1451280.3701 0
RGBA;F 2 heal 1451280.3701 0
RGBA;F 2 dodge 1451280.3701 0
RGBA;F 2 layer 1451280.3701 0
RGBA;F fill 1551936.9810 12838
";

/// What `warp.byn` prints.
const WARPED: &str = "\
one mark, in hundredths of a pixel
0
0
0
many marks
56
151
49.5 59.5
0 0 0 0
what stays
True False
True True
True
[255 255 255 255   0   0] [255 255 255 255   0   0]
in an editor
True without a stroke
(30, 45, 160, 170)
(50, 30, 175, 160)
True
True
True
True ['Stroke']
True without a stroke
(30, 45, 160, 170)
(50, 30, 175, 160)
True
True
True
True ['Stroke']
[1. 1. 1. 1. 1. 0. 0.] [1. 0. 0.]
two tools in one stroke
True
True
refused
a place must be finite
the amount of a push is 0 to 1, not 1.5
a picture grows by more than -1 and at most 100, not -1.0
a turn is at most 36,000 degrees, not inf
a brush so small cannot go so far at once
a brush so small cannot go so far at once
a brush so small cannot go so far at once
";

/// What `cage.byn` prints.
const CAGED: &str = "\
stretched True
outside True
moved True
old place True
filled [0. 0. 1.] 0.0
dent [0. 0. 0.] 0.166 0.294
even True
same True
to a point True
from a point [0.2 0.2 0. ]
away True
from away 0.005
crossed True
clear [0, 0, 0, 0] RGBA
L L
I;16 I;16
RGB RGB
RGB;16 RGB;16
L;F L;F
LA LA
a cage has at least 3 corners, not 2
a cage of 4 corners cannot get 3
a corner must stay within 1e9 pixels of the picture
a corner must stay within 1e9 pixels of the picture
unknown color specifier: 'no colour'
";
