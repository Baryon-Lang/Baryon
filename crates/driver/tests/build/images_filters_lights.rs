//! The filters of `images.filters` that add light to a picture or take it away, as GIMP's menu Light
//! and Shadow does (roadmap 4.8.10.11).

use super::images::{page_holds, printed};
use std::io;

/// Each filter puts as much light at each place as its rule says, keeps the mode and the size of the
/// picture, does the same for the same seed, and refuses what it cannot do.
#[test]
fn light_falls_where_the_rules_say() -> io::Result<()> {
    let found = printed(
        "images-lights",
        include_str!("../fixtures/images/lights.byn"),
        &[],
    )?;
    assert_eq!(found, LIGHTS);
    Ok(())
}

/// What `lights.byn` prints.
const LIGHTS: &str = "\
bloom 1.50 True True True True True
vignette 0.01 0.296 0.300 0.99
True True 1.0 ##.. .#.. ##.# ###. True False
supernova 1.00 True True 0.000 True False
sparkle [True, True, True, False] 0.063 False True False True True
flare True False True True
[(64, 64)] [(64, 64)] [(64, 64)] [(64, 64)] [(64, 64)] (8, 6) (8, 6) (8, 6) (8, 6) (8, 6)
threshold is 0 to 1, not 1.5
softness is 0 to 1, not -0.1
radius must be >= 0
strength must be >= 0, not inf
unknown color specifier: 'no colour'
radius and gamma must be > 0
radius and gamma must be > 0
softness is 0 to 1, not 2.0
proportion is 0 to 1, not -1.0
squeeze is between -1 and 1, not 1.0
a setting must be finite
a setting must be finite
a center is at most 1e9 pictures away
radius must be > 0
spokes is 1 to 100000, not 0
unknown color specifier: ''
hues is 0 to 1, not 1.1
a seed is at least 0, not -1
threshold is 0 to 1, not -0.1
length is 1 to 10000, not 0
points is 1 to 100, not 101
a setting must be finite
strength must be >= 0, not -1.0
density is 0 to 1, not 1.5
unknown color specifier: 'none'
size is above 0 and at most 1000, not 0.0
strength must be >= 0, not nan
";

/// The program of the page on light prints what the page says.
#[test]
fn the_page_on_light_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-lights",
        include_str!("../../../../docs/reference/image-lights.md"),
        1,
    )
}
