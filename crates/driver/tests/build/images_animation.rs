//! `images.animation` (roadmap 4.8.10.20): the effects of GIMP's Filters > Animation menu.

use super::images::{page_holds, printed};
use std::io;

/// Each effect gives as many pictures as asked for, with the light in between, moves the way it
/// should and comes back to its start, keeps the mode, and refuses what cannot be.
#[test]
fn animations_move_as_asked() -> io::Result<()> {
    let found = printed(
        "images-animation",
        include_str!("../fixtures/images/animation.byn"),
        &[],
    )?;
    assert_eq!(found, ANIMATION);
    Ok(())
}

/// What `animation.byn` prints.
const ANIMATION: &str = "\
blend 8 5 True True [225, 0, 137] [188, 0, 188] [225, 0, 137]
alone 1 2
blur True True False True
clear [255, 0, 0, 128]
burn 9 True [128, 128, 128] 127 [253, 17, 17] [0, 0, 0] [0, 0, 0]
corona True 0 0
glass [255, 0, 0, 0] True
cold [128, 128, 128]
globe 8 RGBA (40, 40) [0, 0, 0, 0] True True True
left RGB [0, 255, 0] True
ripple 4 False False True True False
wave 4 True True False
L True True True True LA
LA True True True True LA
RGB True True True True RGBA
RGBA True True True True RGBA
I;16 True True True True LA;16
RGBA;16 True True True True RGBA;16
RGB;F True True True True RGBA;F
8 3 12 8 8
a blend needs a picture
images do not match
images do not match
between is 0 to 10000, not -1
a setting must be finite
images do not match
unknown color specifier: 'no colour'
speed must be > 0, not 0.0
there are at most 10000 pictures, not 108000000.0
fade must be >= 0
count is 1 to 10000, not 0
a setting must be finite
a setting must be finite
scale must be >= 2, not 1.0
a seed is at least 0, not -1
count is 1 to 10000, not 0
there are at most 10000 pictures, not inf
period must be > 0, not 0.0
";

/// The program of the page on animations prints what the page says.
#[test]
fn the_page_on_animations_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-animation",
        include_str!("../../../../docs/reference/image-animation.md"),
        1,
    )
}
