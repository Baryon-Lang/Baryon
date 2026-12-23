//! `images.retouch` (roadmap 4.8.17): clone and the other tools that repair a picture.

use super::images::printed_beside;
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
