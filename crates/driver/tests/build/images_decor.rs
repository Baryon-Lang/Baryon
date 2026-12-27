//! The frames, wear and stencils of `images.filters`, as in GIMP's Decor menu (roadmap 4.8.10.17
//! and 4.8.10.18).

use super::images::{page_holds, printed};
use std::io;

/// Borders are as light as the manual says, corners and film have their sizes, ragged edges, fog
/// and stains cover as much as they should, stencils have a dark and a light side, modes and sizes
/// are those the page promises, and what cannot be is refused.
#[test]
fn frames_wear_and_stencils_follow_their_rules() -> io::Result<()> {
    let found = printed(
        "images-decor",
        include_str!("../fixtures/images/decor.byn"),
        &[],
    )?;
    assert_eq!(found, DECOR);
    Ok(())
}

/// What `decor.byn` prints.
const DECOR: &str = "\
border (60, 42) True
[62, 55, 231] [26, 19, 195] [14, 7, 183] [50, 43, 219] True
bare True (40, 36)
held [255] [0]
round [255, 0, 0, 0] [255, 0, 0, 253] True
square RGBA [128, 128, 128, 255] (40, 30)
film (380, 350) [0, 0, 0] [255, 0, 0] [255, 0, 0] [0, 0, 0] [0, 0, 0]
holes [0, 0, 255] [0, 0, 0] [0, 0, 0] [255, 255, 255, 255, 255, 255, 255, 255]
written True True
standing (350, 380) (3, 3)
torn True True 1.0
squares True 1.0
shadow True False
clear [255, 0, 0, 204]
none True seeds True False
fog True True True True
stains True True True True
old True True True [26, 26, 26]
cut [128, 128, 128] [128, 128, 128] True True
raised True True
level True True
badge RGBA [0, 0, 0, 0] 255 True True True
mirror [192, 128, 64, 255] [192, 0, 0, 255]
L True LA RGBA
LA True LA RGBA
RGB True RGBA RGBA
RGBA True RGBA RGBA
I;16 True LA;16 RGBA;16
RGBA;16 True RGBA;16 RGBA;16
RGB;F True RGBA;F RGBA
(24, 29) (0, 5) (0, 5) (0, 5) (0, 5) (0, 5) (0, 5) (0, 5) (0, 0)
width is 0 to 10000, not -1
contrast is 0 to 1, not 1.5
unknown color specifier: 'no colour'
granularity is 1 to 1000000, not 0
a setting must be finite
shadow is 0 to 1, not 2.0
radius must be >= 0
unknown color specifier: 'no colour'
scale must be >= 2, not 1.0
roughness is 0 to 1, not nan
count is 0 to 1000, not -1
size is above 0 and at most 100, not 0.0
a seed is at least 0, not -1
brown is 0 to 1, not 2.0
images do not match
depth is 0 to 1000, not -1.0
width must be >= 1, not 0.0
surroundings has no pixels
";

/// The program of the page on frames prints what the page says.
#[test]
fn the_page_on_frames_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-decor",
        include_str!("../../../../docs/reference/image-decor.md"),
        1,
    )
}
