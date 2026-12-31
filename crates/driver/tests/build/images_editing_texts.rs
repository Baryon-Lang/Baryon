//! Texts in boxes in `images.editing` (roadmap 4.8.206), scaled ones (roadmap 4.8.212) and those
//! with space between their letters (roadmap 4.8.222), as a built program uses them.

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
another shape: 16.37, lines 1.64 apart, at (30, 10), box (0, 0), 2 lines, True
begun: 40.00, lines 4.00 apart, at (60, 30), box (0, 0), 2 lines, True
mirrored: 40.00, lines 4.00 apart, at (340, 30), box (0, 0), 2 lines, True
the layer at half its size: 20.00, lines 2.00 apart, at (30, 15), box (0, 0), 2 lines, True
turned: 40.00, lines 4.00 apart, at (61, 27), box (0, 0), 2 lines, True
moved, a part outside: 40.00, lines 4.00 apart, at (-30, 50), box (0, 0), 2 lines, True
wider than high: 57.97, lines 5.80 apart, at (90, 42), box (0, 0), 2 lines, True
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

/// More or less space between the letters of a text moves each by as much as in GIMP, breaks lines
/// in a box elsewhere, and is scaled with the letters.
#[test]
fn a_text_has_space_between_its_letters() -> io::Result<()> {
    let found = printed(
        "images-editing-spaced-texts",
        include_str!("../fixtures/images/editing_spaced_texts.byn"),
        &[],
    )?;
    assert_eq!(found, SPACED_TEXTS);
    Ok(())
}

/// What `editing_spaced_texts.byn` prints: for each word and space the columns where its letters
/// begin and end and the place of each; the lines in a box; a text after scaling; and words of many
/// letters.
const SPACED_TEXTS: &str = "\
Hello 10.0 [6, 40, 58, 89, 107, 113, 134, 140, 158, 189] [0.0, 55.1, 102.0, 128.7, 155.4, 192.1]
Hello -3.0 [6, 40, 45, 76, 81, 87, 95, 101, 106, 137] [0.0, 42.1, 76.0, 89.7, 103.4, 140.1]
AVAV 10.0 [0, 41, 48, 88, 95, 135, 142, 182] [0.0, 47.2, 94.4, 141.6, 182.7]
AVAV -3.0 [0, 143] [0.0, 34.2, 68.4, 102.6, 143.7]
H 10.0 [6, 40] [0.0, 45.1]
H -3.0 [6, 40] [0.0, 45.1]

['The moon'] 20.0 280.0
['over the'] 20.0 280.0
['sea, wide'] 20.0 241.2
[204.8, 204.8]

20.0 2.0 2.0
the space between letters is no number

10437.9 True
long words: True
";

/// Letters of a text have a size, a colour or a font of their own: they stand on one baseline, keep
/// their look while words are typed, and are scaled with the picture.
#[test]
fn letters_of_a_text_have_their_own_look() -> io::Result<()> {
    let found = printed(
        "images-editing-parted-texts",
        include_str!("../fixtures/images/editing_parted_texts.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/editing_parted_texts.txt")
    );
    Ok(())
}

/// A text that is turned, slanted, mirrored or stretched stays a text, whose letters lie where the
/// pixels of the level one would go, and only a perspective makes it pixels.
#[test]
fn a_text_with_a_matrix_stays_a_text() -> io::Result<()> {
    let found = printed(
        "images-editing-turned-texts",
        include_str!("../fixtures/images/editing_turned_texts.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/editing_turned_texts.txt")
    );
    Ok(())
}

/// A text stands on a path, straight or bent, with several lines and looks, is scaled with its
/// picture, and is refused when the path is none.
#[test]
fn a_text_stands_on_a_path() -> io::Result<()> {
    let found = printed(
        "images-editing-path-texts",
        include_str!("../fixtures/images/editing_path_texts.byn"),
        &[],
    )?;
    assert_eq!(
        found,
        include_str!("../fixtures/images/editing_path_texts.txt")
    );
    Ok(())
}
