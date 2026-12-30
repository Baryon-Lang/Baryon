//! The last filters of GIMP's menus Enhance, Edge-Detect and Noise in `images.filters` (roadmap
//! 4.8.10.22).

use super::images::printed;
use std::io;

/// Steps get smooth and straight edges stay, dots go and edges glow as strongly as said, noise in
/// hue moves no farther than asked, modes stay, and what cannot be is refused.
#[test]
fn filters_of_nearby_pixels_follow_their_rules() -> io::Result<()> {
    let found = printed(
        "images-nearby",
        include_str!("../fixtures/images/nearby.byn"),
        &[],
    )?;
    assert_eq!(found, NEARBY);
    Ok(())
}

/// What `nearby.byn` prints.
const NEARBY: &str = "\
stairs [242, 242, 242] [94, 94, 94] [255, 255, 255] [0, 0, 0]
box [255, 0, 0] [0, 0, 0] [213, 0, 0]
dot True
clear [255, 0, 0, 28]
even True
mean True True
median True True
optimal True
faint True
sharpen True True
small True
neon True [0, 0] [0, 0, 0] RGB
strength True
wide True True
hue 1 128 128 True True
hue 8 128 128 True True
grey True True True True True
seed True False
L True LA True RGB True RGBA True I;16 True RGBA;16 True RGB;F True (0, 5) (0, 5) (0, 5) (0, 5)
odd (5, 5) (5, 5) (5, 5) (5, 5)
alpha is 0 to 1, not 1.5
radius is 0.33 to 1, not 0.2
radius is 0.33 to 1, not nan
radius must be >= 0.5, not 0.1
strength must be >= 0
hue is 0 to 180, not 181.0
saturation is 0 to 1, not 2.0
value is 0 to 1, not -0.1
dulling is 1 to 8, not 0
lightness and chroma are 0 to 100, not 101.0
lightness and chroma are 0 to 100, not nan
a seed is at least 0, not -1
";
