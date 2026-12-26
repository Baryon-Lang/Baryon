//! The canvas, cloth, ribbons and strokes of `images.filters`, as in GIMP's Artistic menu (roadmap
//! 4.8.10.15).

use super::images::printed;
use std::io;

/// Canvas and cloth have a relief that light falls on, ribbons are as light at each place as their
/// geometry says, strokes run along the edges and mix what lies on them, modes and sizes are those
/// the page promises, and what cannot be is refused.
#[test]
fn fabrics_and_strokes_follow_their_rules() -> io::Result<()> {
    let found = printed(
        "images-fabrics",
        include_str!("../fixtures/images/fabrics.byn"),
        &[],
    )?;
    assert_eq!(found, FABRICS);
    Ok(())
}

/// What `fabrics.byn` prints.
const FABRICS: &str = "\
canvas True True True
level True
side True
seeds True False
cloth True True True
level True
lying True
edge True
top 1.000 hole 0.000 0.000 under True
even 1.0 1.0 1.0 0.0
solid True
threads True True True
seeds True
along True over True True True
even True True
guide 62 62 0
clear [0, 0, 255, 118] [0, 0, 0, 0]
L True
LA True
RGB True
RGBA True
I;16 True
RGBA;16 True
RGB;F True
(0, 5) (0, 5) (0, 5) (0, 5)
(9, 9) (9, 9) True
elevation is above 0 to 90, not 0.0
a setting must be finite
size must be >= 2, not 1.0
a seed is at least 0, not -1
blur is 0 to 1000, not (9.0, 1001.0)
blur is 0 to 1000, not (nan, 9.0)
a setting must be finite
width and length must be >= 1, not 0.0
spacing must be >= 0
shadow is 0 to 1, not 2.0
density is 0 to 1, not nan
width and length must be >= 1, not 0.0
images do not match
length must be <= 10000, not 20000.0
smoothness must be >= 0
";
