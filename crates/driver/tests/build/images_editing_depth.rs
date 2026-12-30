//! `Editor` of `images.editing` with more than 8 bits for a colour (roadmap 4.8.92).

use super::images::printed;
use std::io;

/// Layers of 16 bits and of floats keep their samples through every kind of change, each of which
/// can be taken back, and in files with room for them. `merge_layers` gives the same for them the
/// quick way and the slow one.
#[test]
fn an_editor_keeps_more_than_eight_bits() -> io::Result<()> {
    let found = printed(
        "images-editing-depth",
        include_str!("../fixtures/images/editing_depth.byn"),
        &[],
    )?;
    assert_eq!(found, DEPTH);
    Ok(())
}

/// What `editing_depth.byn` prints: the modes, whether pictures are as near as they should be, how
/// many shades are left, and the bytes of a step.
const DEPTH: &str = "\
RGB;16 in RGBA;16 makes RGB;16 True
['RGBA;16', 'RGBA;16', 'RGBA;16', 'RGBA;16'] True
o.xcf RGBA;16 False True
o.png RGBA;16 False True
o.tif RGBA;16 False True
o.pam RGBA;16 False True
o.bmp RGBA False True
o.webp RGBA False True
back: True True
again: 0.0 True
RGB;F in RGBA;F makes RGB;F True
['RGBA;F', 'RGBA;F', 'RGBA;F', 'RGBA;F'] True
o.xcf RGBA;F False True
o.png RGBA;16 False True
o.tif RGBA;F False True
o.pam RGBA;16 False True
o.bmp RGBA False True
o.webp RGBA False True
back: True True
again: 0.0 True
RGBA;16 True True
True RGBA;16
RGBA 0.0 True True
True True
RGBA;16 ['RGBA;16', 'RGBA;16', 'RGBA;16', 'RGBA;16']
layers have the mode RGBA, RGBA;16 or RGBA;F, not RGB;16
RGBA;F RGBA
RGBA keeps 149 shades
RGBA;16 keeps 4626 shades
RGB 0 4
RGB;16 0 8
RGB;F 0 16
other than the slow way: 0
turned: 0.0 1.0
  as with 8 bits: True
turned: 0.0 6.0
  as with 8 bits: True
";
