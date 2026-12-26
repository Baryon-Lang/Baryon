//! Strokes of an `Editor` of `images.editing` with every kind of brush (roadmap 4.8.134).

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
