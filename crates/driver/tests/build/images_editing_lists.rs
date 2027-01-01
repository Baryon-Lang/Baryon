//! What a window needs of `images.editing`: its lists of layers and of steps (roadmap 4.8.93), and
//! a picture that follows a change near effects (roadmap 4.8.141) and a new layer at once.

use super::images::printed;
use std::io;

/// Small pictures of layers, groups and masks in every mode, a layer and a group put to every place
/// of a list and back, names, and 200 ways from one of 17 states of a picture to another.
#[test]
fn an_editor_lists_its_layers_and_steps() -> io::Result<()> {
    let found = printed(
        "images-editing-lists",
        include_str!("../fixtures/images/editing_lists.byn"),
        &[],
    )?;
    assert_eq!(found, LISTS);
    Ok(())
}

/// What `editing_lists.byn` prints: colours of the small pictures, each layer's places with what
/// the list is then, with a dot for each group that a layer lies in, and the names of the steps.
const LISTS: &str = "\
in (30, 30): 30 by 10
in (30, 5): 15 by 5
in (1, 1): 1 by 1
in (1000, 1000): 300 by 100
RGBA 74 99 147 | 153 153 153 | 204 204 204
  its mask: 255 255 255 | 0 0 0
RGBA;16 74 99 147 | 153 153 153 | 204 204 204
  its mask: 255 255 255 | 0 0 0
RGBA;F 74 99 147 | 153 153 153 | 204 204 204
  its mask: 255 255 255 | 0 0 0
under it: 255 128 0
the group: 255 128 0 | 153 153 153
white without a mask: 255 255 255
there is no layer 3: there are 3
there is no layer -1: there are 3
a picture has at least one pixel, not 0 by 9
an empty group: 204 204 204
unlike the picture with odd numbers: 0
a .b .c G d
a to 0: a .b .c G d | .a .b .c G d
a to 1: a .b .c G d | .a .b .c G d
a to 2: .b .a .c G d
a to 3: .b .c .a G d
a to 4: .b .c G a d
a to 5: .b .c G d a
b to 0: b a .c G d
b to 1: a b .c G d | a .b .c G d
b to 2: a b .c G d | a .b .c G d
b to 3: a .c .b G d
b to 4: a .c G b d
b to 5: a .c G d b
c to 0: c a .b G d
c to 1: a c .b G d | a .c .b G d
c to 2: a .b .c G d
c to 3: a .b .c G d
c to 4: a .b G c d
c to 5: a .b G d c
G to 0: .b .c G a d
G to 1: a .b .c G d
G to 2: a .b .c G d
G to 3: a .b .c G d
G to 4: a .b .c G d
G to 5: a d .b .c G
d to 0: d a .b .c G
d to 1: a d .b .c G | a .d .b .c G
d to 2: a .b .d .c G
d to 3: a .b .c .d G
d to 4: a .b .c G d
d to 5: a .b .c G d
wrong: 0
there is no place -1 among 5 layers
there is no place 6 among 5 layers
['Name', 'Name'] Picture Sky 2
Picture Paint 1
Picture Sky 1 of 2
['Name', 'Look', 'Name', 'Look']
['Stroke', 'Green', 'Look', 'Copy layer', 'Fill', 'Move', 'Group', 'Order', 'Turn', 'Crop', 'Colour depth', 'Mask', 'Name', 'Remove group', 'Merge', 'Resize']
steps: 16 16
wrong: 0
['Stroke', 'Green', 'Look', 'Fill']
there is no step -1: there are 4
there is no step 5: there are 4
layer: New, Paint 1, New
layer in a group: New, Both, New
copy: New, Paint 1, New
group: Both, Paint 1, Both
no group: Paint 1, Both, Paint 1
less: Picture, Paint 1, Picture
";

/// After a small change to layers with effects, the picture is what the same layers make when they
/// are put together whole, pixel by pixel, in a group with a shadow of its own too. A stroke says
/// all that it changed.
#[test]
fn an_editor_refreshes_as_far_as_effects_reach() -> io::Result<()> {
    let found = printed(
        "images-editing-near",
        include_str!("../fixtures/images/editing_near.byn"),
        &[],
    )?;
    assert_eq!(found, NEAR);
    Ok(())
}

/// What `editing_near.byn` prints: how often the picture was not whole, and for each of eight tools
/// how much its strokes changed and did not say so.
const NEAR: &str = "\
['DROP_SHADOW', 'STROKE'] 0
in a group 0
['DROP_SHADOW'] 0
in a group 0
['OUTER_GLOW'] 0
in a group 0
['OUTER_GLOW'] 0
in a group 0
['STROKE', 'COLOR_OVERLAY'] 0
in a group 0
['STROKE'] 0
in a group 0
['GRADIENT_OVERLAY'] 0
in a group 0
['PATTERN_OVERLAY'] 0
in a group 0
['PATTERN_OVERLAY'] 0
in a group 0
['DROP_SHADOW'] 0
in a group 0
['OUTER_GLOW'] 0
in a group 0
['INNER_SHADOW', 'INNER_GLOW', 'SATIN', 'BEVEL'] 0
in a group 0
effects of a clear layer 0
of a small one 0
in a group 0
not said to have changed [0, 0, 0, 0, 0, 0, 0, 0]
";

/// A clear layer above an adjustment with nothing below it changes the picture, and `undo` and
/// `redo` take that back and make it again.
#[test]
fn a_clear_layer_above_an_adjustment_redraws_the_picture() -> io::Result<()> {
    let found = printed(
        "images-editing-above-adjustment",
        include_str!("../fixtures/images/editing_above_adjustment.byn"),
        &[],
    )?;
    let expected = "True [128  64  32]\nTrue [0 0 0]\nTrue [128  64  32]\nTrue [0 0 0]\n";
    assert_eq!(found, expected);
    Ok(())
}

/// The room that `Editor.crop` adds gets a colour as a layer below the others, in one step that an
/// undo takes back and a redo makes again, with 8 bits, 16 bits and floats.
#[test]
fn an_editor_gives_new_room_a_colour() -> io::Result<()> {
    let found = printed(
        "images-editing-rim",
        include_str!("../fixtures/images/editing_rim.byn"),
        &[],
    )?;
    let of_a_mode = "\
(12, 12) [Rim Picture Paint 1 Dot] on Dot: [255, 255, 255] [64, 96, 128] True ['Add layer', 'Fill', 'Crop']
(8, 6) [Picture Paint 1 Dot] on Dot: [64, 96, 128] [64, 96, 128]
(12, 12) [Rim Picture Paint 1 Dot] on Dot: [255, 255, 255] [64, 96, 128]
(13, 12) [Rim Picture Paint 1 Dot] on Dot: [0, 0, 0] [64, 96, 128] False
(8, 7) [Rim Picture Paint 1 Dot] on Dot: [255, 255, 255] [64, 96, 128]
(8, 7) [Rim Picture Paint 1 Dot] on Dot: [255, 255, 255] [64, 96, 128]
";
    let expected = [of_a_mode; 3].concat() + "unknown color specifier: 'no colour'\n";
    assert_eq!(found, expected);
    Ok(())
}
