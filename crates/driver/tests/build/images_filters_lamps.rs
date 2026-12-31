//! The lamps of `images.filters`, over a picture and on a plane, a sphere, a box and a cylinder, as
//! in GIMP's Lighting Effects and Map Object (roadmap 4.8.10.13).

use super::images::{page_holds, printed};
use std::io;

/// Each lamp makes a place as light as Phong's rules say, each body looks as large as geometry says
/// and shows the right picture on each face, modes and sizes are those the page promises, and what
/// cannot be is refused.
#[test]
fn lamps_and_bodies_follow_their_rules() -> io::Result<()> {
    let found = printed(
        "images-lamps",
        include_str!("../fixtures/images/lamps.byn"),
        &[],
    )?;
    assert_eq!(found, LAMPS);
    Ok(())
}

/// What `lamps.byn` prints.
const LAMPS: &str = "\
sun 0.300 1.300 1.300 0.300
bulb 1.300 True True
spot 1.300 True True 0.300
aimed [False, False, True, False]
glint 2.000 True
metal 2.000 0.000
slope 1.300 0.300
mirror [0.0, 0.0, 1.0] [1.0, 0.0, 0.0] [0.0, 0.0, 0.0] 
plane True [1.0, 0.0] [1.0, 1.0, 0.0] [0.0, 1.0]
tipped True 16.7 [False, True, True, False]
floor 1.0 1.0 0.0
ball True RB RR BB GG 
box True R G B RG GB RB tin R G B 1.300 0.300
L ['L', 'LA', 'LA'] (20, 16) (20, 16)
LA ['LA', 'LA', 'LA'] (20, 16) (20, 16)
RGB ['RGB', 'RGBA', 'RGBA'] (20, 16) (20, 16)
RGBA ['RGBA', 'RGBA', 'RGBA'] (20, 16) (20, 16)
I;16 ['I;16', 'LA;16', 'LA;16'] (20, 16) (20, 16)
RGBA;16 ['RGBA;16', 'RGBA;16', 'RGBA;16'] (20, 16) (20, 16)
RGB;F ['RGB;F', 'RGBA;F', 'RGBA;F'] (20, 16) (20, 16)
(0, 5) (0, 5) RGBA
a setting must be finite
elevation is above 0 to 90, not 0.0
strength must be >= 0, not -1.0
a setting must be finite
height is above 0 and at most 1000, not 0.0
unknown color specifier: 'no colour'
angle is above 0 to 180, not 0.0
softness is 0 to 1, not 2.0
a setting must be finite
a setting of a material must be >= 0, not -1.0
mirror is 0 to 1, not 1.5
images do not match
a setting must be finite
distance is 0.1 to 1000, not 0.0
a setting must be finite
radius is above 0 and at most 100, not 0.0
the eye is inside the body: make it smaller, or distance larger
a box has 1 or 6 pictures, not 2
the eye is inside the body: make it smaller, or distance larger
size is above 0 and at most 100, not inf
a cylinder has 1 or 3 pictures, not 0
length is above 0 and at most 100, not -1.0
";

/// The program of the page on lamps prints what the page says.
#[test]
fn the_page_on_lamps_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-lamps",
        include_str!("../../../../docs/reference/image-lamps.md"),
        1,
    )
}
