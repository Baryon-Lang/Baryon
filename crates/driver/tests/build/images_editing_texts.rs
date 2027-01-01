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
