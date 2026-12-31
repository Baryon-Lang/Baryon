//! Texts in boxes in `images.editing` (roadmap 4.8.206), as a built program uses them.

use super::images::printed;
use std::io;

/// Lines break at spaces, and a word that no line holds inside itself; nothing shows outside of the
/// box or the picture; a box is a step like any other; and a box without a size is refused.
#[test]
fn a_text_fills_its_box() -> io::Result<()> {
    let found = printed(
        "images-editing-text-boxes",
        include_str!("../fixtures/images/editing_text_boxes.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/editing-text-boxes-printed.txt")
    );
    Ok(())
}

/// A text that is scaled and keeps its shape is written anew in its new size, in a box, in a group
/// and below a filter too. Turned, mirrored or pulled out of shape it is pixels, until `undo`.
#[test]
fn an_editor_keeps_texts_that_are_scaled() -> io::Result<()> {
    let found = printed(
        "images-editing-scaled-texts",
        include_str!("../fixtures/images/editing_scaled_texts.byn"),
        &[],
    )?;
    assert_eq!(found, SCALED_TEXTS);
    Ok(())
}

/// What `editing_scaled_texts.byn` prints: the text after each step and whether its letters are
/// those of a new text, or where its pixels lie.
const SCALED_TEXTS: &str = "\
twice as large: 80.00, lines 8.00 apart, at (120, 60), box (0, 0), 2 lines, True
rounded to pixels: 20.05, lines 2.00 apart, at (30, 15), box (0, 0), 2 lines, True
undone: 80.00, lines 8.00 apart, at (120, 60), box (0, 0), 2 lines, True
made again: 20.05, lines 2.00 apart, at (30, 15), box (0, 0), 2 lines, True
another shape: pixels at (29, 12, 154, 38)
begun: 40.00, lines 4.00 apart, at (60, 30), box (0, 0), 2 lines, True
mirrored: pixels at (93, 37, 341, 111)
the layer at half its size: 20.00, lines 2.00 apart, at (30, 15), box (0, 0), 2 lines, True
turned: pixels at (61, 31, 313, 108)
moved, a part outside: 40.00, lines 4.00 apart, at (-30, 50), box (0, 0), 2 lines, True
wider than high: pixels at (88, 51, 400, 156)
a part of it: pixels at (30, 18, 307, 111)
left in a box: 15.60, lines 2.60 apart, at (13, 13), box (130, 98), 4 lines, True
justify in a box: 15.60, lines 2.60 apart, at (13, 13), box (130, 98), 4 lines, True
below a filter: 60.00, lines 6.00 apart, at (90, 45), box (0, 0), 2 lines, True
True 1 3
and its layer: 30.00, lines 3.00 apart, at (45, 23), box (0, 0), 2 lines, True
what the filter made: pixels at (22, 13, 116, 42)
in a group: 20.00, lines 2.00 apart, at (30, 15), box (0, 0), 2 lines, True
letters of another program: pixels at (49, 49, 101, 61)
";
