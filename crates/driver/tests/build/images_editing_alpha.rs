//! Where the picture of an `Editor` of `images.editing` is clear, for a window that shows something
//! under it, and the colour that a file without an alpha gets there (roadmap 4.8.197).

use super::images::printed;
use std::io;

/// `Editor.alpha` against the alpha of the whole picture, in four parts of 18 states of layers, and
/// files on three backgrounds.
#[test]
fn an_editor_says_where_its_picture_is_clear() -> io::Result<()> {
    let found = printed(
        "images-editing-alpha",
        include_str!("../fixtures/images/editing_alpha.byn"),
        &[],
    )?;
    assert_eq!(found, ALPHA);
    Ok(())
}

/// What `editing_alpha.byn` prints: how many of the four parts are solid all over and how many are
/// wrong, then what a JPEG file and a PNG file hold of a half clear red.
const ALPHA: &str = "\
a photograph: 4 solid, 0 wrong
True
painted on: 4 solid, 0 wrong
multiplied: 4 solid, 0 wrong
more room: 1 solid, 0 wrong
16 bits: 1 solid, 0 wrong
floats: 1 solid, 0 wrong
holes in RGBA: 1 solid, 0 wrong
  in a group: 1 solid, 0 wrong
holes in RGBA;16: 1 solid, 0 wrong
  in a group: 1 solid, 0 wrong
holes in RGBA;F: 1 solid, 0 wrong
  in a group: 1 solid, 0 wrong
a mask: 0 solid, 0 wrong
half shown: 0 solid, 0 wrong
hidden: 0 solid, 0 wrong
a shadow: 0 solid, 0 wrong
cut by a layer: 0 solid, 0 wrong
knocked out: 1 solid, 0 wrong
the picture of 24 by 16 pixels has no such part
the picture of 24 by 16 pixels has no such part
the picture of 24 by 16 pixels has no such part
black [188, 0, 0] [255, 0, 0, 128]
white [255, 187, 188] [255, 0, 0, 128]
#0000ff [189, 0, 188] [255, 0, 0, 128]
unknown color specifier: 'no colour'
";
