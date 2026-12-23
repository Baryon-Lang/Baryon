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

/// Each program of the reference pages prints what the page says.
#[test]
fn the_retouch_pages_print_what_they_say() -> io::Result<()> {
    page_holds(
        "image-retouch",
        include_str!("../../../../docs/reference/image-retouch.md"),
        5,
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
stops is -20 to 20, not nan
stops is -20 to 20, not 21.0
images and selection do not match
";
