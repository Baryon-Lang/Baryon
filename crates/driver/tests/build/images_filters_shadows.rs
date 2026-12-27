//! The filters of `images.filters` that follow the shape of a picture: its shadows, a glow inside
//! it and an edge under a lamp, as in GIMP's menu Light and Shadow (roadmap 4.8.10.12).

use super::images::{page_holds, printed};
use std::io;

/// Each shadow lies where geometry puts it, fades and mixes as its rule says, gives a picture of
/// the mode and the size the page promises, and each filter refuses what it cannot do.
#[test]
fn shadows_lie_where_geometry_puts_them() -> io::Result<()> {
    let found = printed(
        "images-shadows",
        include_str!("../fixtures/images/shadows.byn"),
        &[],
    )?;
    assert_eq!(found, SHADOWS);
    Ok(())
}

/// What `shadows.byn` prints.
const SHADOWS: &str = "\
drop 0.00 1.00 0.50 0.50 0.00 0.00
1.0 0.0 [1. 0. 0. 1.] [1. 1. 1. 1.]
0.00 1.00 1.00 0.00 1.00 0.00
0.00 1.00 1.00 0.00 1.00 1.00
0.00 1.00 1.00 0.00 0.00 0.00
0.00 1.00 1.00 0.00
True (126, 86) RGBA;F 1.00 0.00 (64, 64) LA 0.95 0.88 0.05
long 0.00 1.00 1.00 0.00 0.00; (100, 60) 0.00 1.00 1.00; (120, 80) 1.00 0.00 1.00 1.00 1.00 0.00
0.50 0.15 0.00; 0.50 0.25 0.13 0.00; 1.00 1.00 0.00
0.00 0.75 0.50 True 0.00 0.00 0.00 0.00
standing 1.00 0.00 1.00 0.00 0.00; (100, 60) 1.00 1.00 0.00 0.00
(9, 7)
glow [0.0, 0.0, 1.0, 1.0, 0.0] 0.00 1.00
[0.0, 1.0, 1.0] True True True
bevel 1.414 1.000 0.000 0.707 True True True
lift 0.00 1.00 1.00 0.50 1.00 [1. 0. 0.] [1. 1. 1.] (114, 74)
L ['LA', 'LA', 'LA', 'L', 'L', 'LA']
LA ['LA', 'LA', 'LA', 'LA', 'LA', 'LA']
RGB ['RGBA', 'RGBA', 'RGBA', 'RGB', 'RGB', 'RGBA']
RGBA ['RGBA', 'RGBA', 'RGBA', 'RGBA', 'RGBA', 'RGBA']
I;16 ['LA;16', 'LA;16', 'LA;16', 'I;16', 'I;16', 'LA;16']
RGBA;16 ['RGBA;16', 'RGBA;16', 'RGBA;16', 'RGBA;16', 'RGBA;16', 'RGBA;16']
RGB;F ['RGBA;F', 'RGBA;F', 'RGBA;F', 'RGB;F', 'RGB;F', 'RGBA;F']
(0, 5) (71, 76) (0, 5) (0, 5) (0, 5) (0, 5)
radius must be >= 0
opacity is 0 to 2, not 2.5
offset is at most 1000000 pixels
grow is -10000 to 10000, not nan
unknown color specifier: 'no colour'
a setting must be finite
length is 0 to 1000000 or inf, not -1.0
length is 0 to 1000000 or inf, not nan
midpoint is between 0 and length, not 20.0
opacity is 0 to 2, not -0.5
angle is between 0 and 180, not 0.0
length is above 0 and at most 100, not 0.0
horizon must be above the tip of the shadow, not 2.0
horizon must be above the tip of the shadow, not inf
a setting must be finite
radius must be >= 0
grow is -10000 to 10000, not 20000.0
width is above 0 and at most 1000000, not 0.0
elevation is above 0 to 90, not 0.0
a setting must be finite
shine is 0 to 1, not 1.5
edge is 0 to 10000, not -1
unknown color specifier: ''
opacity is 0 to 2, not nan
the shadow or glow reaches too far: it takes 1000020 by 1000018 pixels
the shadow or glow reaches too far: it takes 1000012 by 1000010 pixels
the shadow or glow reaches too far: it takes 707115 by 707113 pixels
";

/// The program of the page on shadows prints what the page says.
#[test]
fn the_page_on_shadows_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-shadows",
        include_str!("../../../../docs/reference/image-shadows.md"),
        1,
    )
}
