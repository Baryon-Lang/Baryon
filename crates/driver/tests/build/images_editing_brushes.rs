//! Strokes of an `Editor` of `images.editing` with every kind of brush (roadmaps 4.8.134 and
//! 4.8.262).

use super::images::printed;
use std::io;

/// A stroke in pieces leaves what the brush makes of the whole line at once, whatever its marks are:
/// scattered, by pressure or time, or pictures.
#[test]
fn an_editor_paints_with_every_brush() -> io::Result<()> {
    let found = printed(
        "images-editing-brushes",
        include_str!("../fixtures/images/editing_brushes.byn"),
        &[],
    )?;
    assert_eq!(found, BRUSHES);
    Ok(())
}

/// What `editing_brushes.byn` prints: for each brush how far the pieces are from the whole line, and
/// that this changed the picture; for each stamp also whether it erases; then the parts that three
/// dots, a place too far away and two mistakes change.
const BRUSHES: &str = "\
0 True
0 True
0 True
0 True
0 True
True True True
True True True
True True True
True True True
True True True
True True True
(9, 9, 12, 12)
(0, 0, 0, 0)
(69, 9, 72, 12)
(0, 0, 0, 0)
a touch must be finite
a stamp needs a picture
";

/// Every tool that paints or retouches can leave the alpha of the layer as it is, at each depth,
/// and a tag or a lock is a step like any other look.
#[test]
fn an_editor_keeps_the_alpha_of_a_layer() -> io::Result<()> {
    let found = printed(
        "images-editing-kept-alpha",
        include_str!("../fixtures/images/editing_kept_alpha.byn"),
        &[],
    )?;
    assert_eq!(found, KEPT_ALPHA);
    Ok(())
}

/// What `editing_kept_alpha.byn` prints: for each depth and tool whether the alpha stayed, whether a
/// colour changed, whether undo brings all back, and a pixel, which erasing leaves as it was.
const KEPT_ALPHA: &str = "\
RGBA 0 True True True [255, 255, 0, 255]
RGBA 1 True True True [255, 137, 0, 255]
RGBA 2 True False True [255, 0, 0, 255]
RGBA 3 True True True [241, 98, 0, 255]
RGBA 4 True True True
RGBA 5 True True True
RGBA 6 True True True
RGBA 7 True True True [255, 0, 0, 255]
RGBA;16 0 True True True [255, 255, 0, 255]
RGBA;16 1 True True True [255, 137, 0, 255]
RGBA;16 2 True False True [255, 0, 0, 255]
RGBA;16 3 True True True [241, 98, 0, 255]
RGBA;16 4 True True True
RGBA;16 5 True True True
RGBA;16 6 True True True
RGBA;16 7 True True True [255, 0, 0, 255]
RGBA;F 0 True True True [255, 255, 0, 255]
RGBA;F 1 True True True [255, 137, 0, 255]
RGBA;F 2 True False True [255, 0, 0, 255]
RGBA;F 3 True True True [241, 98, 0, 255]
RGBA;F 4 True True True
RGBA;F 5 True True True
RGBA;F 6 True True True
RGBA;F 7 True True True [255, 0, 0, 255]
['Look'] ColorTag.BLUE [128  96  64]
1.0 True
ColorTag.NONE False
";
