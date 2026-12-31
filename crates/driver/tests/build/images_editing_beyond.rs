//! Layers of an `Editor` of `images.editing` that reach past the picture (roadmap 4.8.228 and
//! 4.8.234).

use super::images::printed;
use std::io;

/// What lies outside of the picture stays on its layer through moves, steps, files, copies, masks,
/// texts and merging. Random changes give in a small picture, to the last value, what they give in
/// one so large that nothing leaves it.
#[test]
fn layers_keep_what_lies_outside_of_the_picture() -> io::Result<()> {
    let found = printed(
        "images-editing-beyond",
        include_str!("../fixtures/images/editing_beyond.byn"),
        &[],
    )?;
    assert_eq!(found, BEYOND);
    Ok(())
}

/// What lies outside of the picture is scaled, turned and mirrored along, stays through `crop` when
/// asked to, and takes part in a filter used on all of the layer. Random changes give what they give
/// in a picture so large that nothing leaves it, but for rounding.
#[test]
fn layers_take_what_lies_outside_through_other_shapes() -> io::Result<()> {
    let found = printed(
        "images-editing-reshaped",
        include_str!("../fixtures/images/editing_reshaped.byn"),
        &[],
    )?;
    assert_eq!(found, RESHAPED);
    Ok(())
}

/// Undo and redo of a move whose parts of the picture before and after meet at a corner.
#[test]
fn a_move_is_made_again_where_its_ends_meet() -> io::Result<()> {
    let found = printed(
        "images-editing-moved-again",
        include_str!("../fixtures/images/editing_moved_again.byn"),
        &[],
    )?;
    assert_eq!(found, "True True\nTrue True\nTrue True\n");
    Ok(())
}

/// What `editing_beyond.byn` prints: the left, top, right and bottom of what the chosen layer
/// holds, or that it is all inside, and the colours of two pixels of the picture.
const BEYOND: &str = "\
added: (-20, 0, 30, 8) [  0 255   0] [  0 255   0]
moved: (-5, 0, 45, 8) [255   0   0] [255   0   0]
later: (-45, 0, 5, 8) [  0   0 255] [255 255 255]
all outside: (-145, 0, -95, 8) [255 255 255] [255 255 255]
in again: (-20, 0, 30, 8) [  0 255   0] [  0 255   0]
undone: (-20, 0, 30, 8) [  0 255   0] [  0 255   0]
redone: (-20, 0, 30, 8) [  0 255   0] [  0 255   0]
painted, gone: (-28, 0, 22, 8) [  0 255   0] [  0   0 255]
painted, back: (-20, 0, 30, 8) [  0 255   0] [0 0 0]
whole.xcf (-20, 0) (50, 8)
  opened, moved: (-40, 0, 10, 8) [  0   0 255] [  0   0 255]
whole.psd (-20, 0) (50, 8)
  opened, moved: (-40, 0, 10, 8) [  0   0 255] [  0   0 255]
from layers: (-20, 0, 30, 8) [  0 255   0] [0 0 0]
from an editor: (-20, 0, 30, 8) [  0 255   0] [0 0 0]
merged alike: True
copied: (-20, 0) (50, 8)
pasted: (-20, 0, 30, 8) [  0 255   0] [0 0 0]
cut: inside [255 255 255] [255 255 255]
uncut: (-20, 0, 30, 8) [  0 255   0] [0 0 0]
selected: (2, 0) (4, 8)
a part cleared: (-20, 0, 30, 8) [  0 255   0] [255 255 255]
filled, moved: (-40, 0, 10, 8) [255 255   0] [255 255   0]
masked, moved: (-17, 0, 33, 8) [255   0   0] [  0 255   0]
applied, moved: (-26, 0, 24, 8) [255 255 255] [255 255 255]
without it: (-20, 0, 30, 8) [  0 255   0] [0 0 0]
filtered, moved: (-40, 0, 10, 8) [  0   0 255] [  0   0 255]
unfiltered: (-40, 0, 10, 8) [  0   0 255] [  0   0 255]
text: True
longer: True
short: 1
undone: True
merged: (-20, 0, 30, 8) [  0 255   0] [0 0 0]
deeper: (-20, 0, 30, 8) [  0 255   0] [0 0 0]
cropped: inside [  0 255   0] [0 0 0]
uncropped: (-20, 0, 30, 8) [  0 255   0] [0 0 0]
flattened: inside [  0 255   0] [0 0 0]
counted: True
random: []
";

/// What `editing_reshaped.byn` prints: the size of the picture, the box of all that is on the chosen
/// layer, and the colour of a pixel at the left of the picture.
const RESHAPED: &str = "\
added: (10, 8) (-20, 0, 30, 8) [  0 255   0]
moved: (10, 8) (-70, 0, -20, 8) [255 255 255]
back: (10, 8) (-20, 0, 30, 8) [  0 255   0]
the same step: (10, 8) (-30, 0, 20, 8) [  0   0 255]
undone: (10, 8) (-20, 0, 30, 8) [  0 255   0]
mirrored: (10, 8) (-20, 0, 30, 8) [  0 255   0]
turned: (8, 10) (0, -20, 8, 30) [  0 255   0]
doubled: (20, 16) (-41, 0, 61, 16) [ 52 203   0]
levelled: (5, 4) (0, 0, 5, 4) [  0 255   0]
cut: (5, 8) (0, 0, 5, 8) [  0 255   0]
kept: (4, 8) (-24, 0, 26, 8) [  0 255   0]
larger: (50, 8) (0, 0, 50, 8) [255   0   0]
as before: (10, 8) (-20, 0, 30, 8) [  0 255   0]
whole: (-20, 0) (50, 8) (-22, -2)
grey: (10, 8) (0, 0, 50, 8) [76 76 76]
grey inside: (10, 8) (0, 0, 50, 8) [255   0   0]
grey selected: (10, 8) (0, 0, 50, 8) [255   0   0]
grey yellow: (10, 8) (0, 0, 50, 8) [226 226 226]
yellow: (10, 8) (0, 0, 50, 8) [255 255   0]
all undone: (10, 8) (-20, 0, 30, 8) [  0 255   0]
the image does not cover the picture
the image does not cover the picture
a mask is replaced from the picture's corner on
empty: None
random: []
";
