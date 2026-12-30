//! The patches of colour and the strokes of a brush of `images.filters`, as in GIMP's Artistic menu
//! (roadmap 4.8.10.16).

use super::images::printed;
use std::io;

/// Patches are as many as they should be and end at the edges of a picture, strokes keep to its
/// colours and to the direction asked for, modes and sizes are those the page promises, and what
/// cannot be is refused.
#[test]
fn patches_and_strokes_follow_their_rules() -> io::Result<()> {
    let found = printed(
        "images-regions",
        include_str!("../fixtures/images/regions.byn"),
        &[],
    )?;
    assert_eq!(found, REGIONS);
    Ok(())
}

/// What `regions.byn` prints.
const REGIONS: &str = "\
count 12 12
one 1 1
edges True True
cells True False [35, 44, 90]
flat 1
clear [0, 0, 255, 255] [0, 0, 255, 0]
clear [0, 0, 255, 255] [0, 0, 255, 0]
flat True
shades True False
relief True True
angle 0.0 False True
angle 90.0 True False
sizes True
L True
LA True
RGB True
RGBA True
I;16 True
RGBA;16 True
RGB;F True
(0, 5) (0, 5) (0, 5)
True True (1, 1)
small 512
infinite (9, 9) (9, 9) (9, 9)
size must be >= 2, not 1.0
compactness must be >= 0
iterations is 1 to 1000, not 0
a setting must be finite
smoothness must be >= 0
a setting must be finite
width is 1 to 1000, not 0.5
length is 1 to 100, not nan
sizes is 1 to 10, not 11
detail is 0 to 1, not 2.0
a setting must be finite
relief must be >= 0
variation is 0 to 1, not 1.5
a seed is at least 0, not -1
";
