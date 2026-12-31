//! `images.editing` (roadmap 4.8.71): every method of its `Editor` without a window, undo and redo
//! of random changes, files, what it refuses, and the reference page's programs.

use super::images::{page_holds, printed};
use super::images_maths::printed_beside;
use std::io;

/// Changes of pixels and of layers do what they say, are taken back and made again to the last
/// pixel, and come back from a file. After 25 random changes, 40 times, the picture that was put
/// together a part at a time is what all its layers make.
#[test]
fn an_editor_changes_undoes_and_saves() -> io::Result<()> {
    let found = printed(
        "images-editing",
        include_str!("../fixtures/images/editing.byn"),
        &[],
    )?;
    assert_eq!(found, EDITING);
    Ok(())
}

/// What `editing.byn` prints.
const EDITING: &str = "\
(40, 30) Picture *Paint 1 16,32,48 False False
no stroke: (0, 0, 0, 0)
stroke: (1, 11, 24, 19)
goes on: (16, 11, 40, 19)
outside: (0, 0, 0, 0)
far away: (0, 0, 0, 0)
behind: (0, 0, 0, 0)
255,255,255 255,255,255 16,32,48
one step: (1, 11, 40, 19)
16,32,48 16,32,48 False True
and again: (1, 11, 40, 19)
255,255,255 255,255,255 True False
fill: (0, 0, 20, 30) 255,0,0 16,32,48
filter: (0, 0, 20, 30) 0,255,255 255,255,255
erased: 16,32,48 255,255,255
line: 255 255 [  0 255 255]
selected: (0, 0, 20, 30)
the rest: (20, 0, 40, 30) 0,255,255 0,0,255
nothing: True True
all: (0, 0, 40, 30) 0,255,0 0,255,0
steps: 6 16,32,48 16,32,48 True
Picture Paint 1 *Top 0,0,255
Picture *Top Paint 1 255,0,0
Picture Top Paint 1 *Twin 0,0,255
Picture Top *Paint 1 255,0,0
faded: 188,0,188
added: 255,0,255
one back: 188,0,188
two back: 255,0,0
Picture Top *Paint 1 255,0,255 ADDITION False
no step in a file: False
Picture *Paint 1 True
Picture *Paint 1 128,128,128
 Red *Pair 255,255,255 255,0,0 255,255,255 False
*Paint 1 (8, 6)
turned: (4, 6) 0,255,0 255,0,0 0,0,255
selected still: False
cut: (2, 3) 0,255,0 0,255,0
wider: (3, 4) 0,0,0 0,255,0 0,0,0
scaled: (9, 8) 0,255,0 Picture *Paint 1
back: (3, 4) (0, 0, 3, 4) True
back: (2, 3) (0, 0, 2, 3) True
back: (4, 6) (0, 0, 4, 6) True
back: (6, 4) (0, 0, 6, 4) True
True Picture *Paint 1 False
again: (9, 8) 0,255,0 True
nothing there: (0, 0, 0, 0) False
moved: (1, 1, 6, 4) 128,128,128 255,0,0
farther: (3, 2, 9, 4) 128,128,128 255,0,0
not at all: (0, 0, 0, 0)
one step: (1, 1, 9, 4) 255,0,0 128,128,128
again: (1, 1, 9, 4) 128,128,128 255,0,0 True
cut: (0, 1, 4, 3) 255,0,0 255,0,0
gone: (0, 1, 2, 3) 128,128,128
back: (1, 1, 4, 3) 128,128,128
three steps: 255,0,0 255,0,0 True
in later steps: 255,0,0 255,0,0
a step of its own: 255,0,0 True
the last try: 0,0,255
one step: 128,128,128 False
not after a redo: 0,0,255
half selected: 188,0,188 188,0,188 True
another layer: 0,0,255
another selection: 188,0,188
copied: (8, 6) (0, 0) False
cut and pasted: Picture *Pasted Paint 1 255,0,0 True
pulled: 0,0,0 255,0,0 255,0,0
one step: *Picture Paint 1 0,0,0
the other: 255,0,0 False
half selected: [255   0   0 153]
elsewhere: Picture Paint 1 *From the first 203,0,170 True
in the middle: 203,0,170 255,0,0 255,0,0
nothing there: None
Picture Paint 1 *Dot 128,128,128 255,0,0 255,0,0
255,255,255 255,0,0 128,128,128 True
Picture *Paint 1 128,128,128 128,128,128 False
0 images do not match
1 images and selection do not match
2 there is no layer 1: there are 1
3 a picture has at least one layer
4 the highest layer has none above it
5 the lowest layer has none below it
6 opacity is 0 to 1, not 1.5
7 unknown color specifier: 'no colour'
8 a picture has at least one pixel
9 height and width must be > 0
10 a picture has at least one pixel, not 0 by 5
no step: False * 128,128,128
missing file
wrong: 0
";

/// A layer's mask is made from a selection, painted, filtered, moved, turned, applied, taken away
/// and saved, and every step of it is taken back. A half clear lowest layer shows black (#3429).
#[test]
fn an_editor_changes_masks() -> io::Result<()> {
    let found = printed(
        "images-editing-masks",
        include_str!("../fixtures/images/editing_masks.byn"),
        &[],
    )?;
    assert_eq!(found, MASKS);
    Ok(())
}

/// What `editing_masks.byn` prints: the red of four places in a row, and whether the picture is
/// what its layers make.
const MASKS: &str = "\
no mask: False 255 255 255 255 True
still none: False 255 255 255 255 True
from a selection: True 255 255 0 0 True
painted: 0 255 0 255 True
negative: 255 0 255 0 True [255, 255, 255, 255]
half: 188 188 188 188 True [255, 0, 0, 255]
hidden: 0 0 0 0 True
back: True 255 255 0 0 True
no mask: False True 255 255 255 255 True
again: True 0 0 0 0 True
applied: True (2, 0, 6, 6) 0 255 255 0 True
taken away: (0, 0, 8, 6) 255 255 255 255 True
selected: (2, 0, 6, 6)
the mask copied: (4, 6) [255, 255, 255, 255]
moved: 0 255 255 0 True
and back over the edge: 255 255 0 0 True
one back: False 0 255 255 0 True
two back: 255 255 0 0 True
copied: True 255 255 0 0 True
mirrored: 0 0 255 255 True
cut: 0 255 255 0 True
larger: (16, 12) 0 0 250 255 True
all back: (8, 6) 2 0 0 0 0 True
half of the lowest: 188 188 188 188 True
none of it on the left: 0 0 188 188 True
from a picture: True 0 188 255 255 True
back: True 255 255 255 255 True
images and selection do not match
opened: False True 0 255 0 0 True
from its file: False True 0 255 0 0 True
a group: False True 255 255 0 0 True
";

/// The whole picture is turned by any angle, with corners that are full or clear, its masks and
/// its layers alike, and taken back. Colours stay where the turn takes them.
#[test]
fn an_editor_turns_the_whole_picture() -> io::Result<()> {
    let found = printed(
        "images-editing-rotate",
        include_str!("../fixtures/images/editing_rotate.byn"),
        &[],
    )?;
    assert_eq!(found, ROTATED);
    Ok(())
}

/// What `editing_rotate.byn` prints: the new size, how far a colour is from where it should be, in
/// millionths, and how much of the picture is clear.
const ROTATED: &str = "\
1.5 True (111, 74) 0 full True clear 0%
1.5 False (123, 84) 0 full False clear 5%
-7.0 True (98, 65) 0 full True clear 0%
-7.0 False (129, 95) 0 full False clear 20%
45.0 True (65, 43) 0 full True clear 0%
45.0 False (142, 142) 0 full False clear 51%
100.0 True (69, 46) 0 full True clear 0%
100.0 False (100, 133) 0 full False clear 26%
359.5 True (114, 76) 0 full True clear 0%
359.5 False (121, 82) 0 full False clear 1%
RGBA RGBA (107, 71) 4109 full True clear 0%
RGBA;16 RGBA;16 (107, 71) 15 full True clear 0%
90.0 True
-180.0 True
-90.0 True
steps 0
mask 0 255
above None 0
back (120, 80) True 1
again True
an angle must be a finite number
an angle must be a finite number
pattern True
small (1, 1)
";

/// A pattern that follows its layer goes along when an editor moves, turns, crops or scales it, and
/// comes back with `undo` and from a file, where `merge_layers` has it.
#[test]
fn an_editor_takes_patterns_along() -> io::Result<()> {
    let found = printed(
        "images-editing-patterns",
        include_str!("../fixtures/images/editing_patterns.byn"),
        &[],
    )?;
    assert_eq!(found, PATTERNS);
    Ok(())
}

/// What `editing_patterns.byn` prints.
const PATTERNS: &str = "\
follows True
moved True
opened True
in layers True
undone True
redone True
moved back True
sent True
undone True
stays True
moved True
opened True
in layers True
undone True
redone True
moved back True
sent True
undone True
cropped True
undone True
resized (26.0, 14.0)
Transpose.ROTATE_90 True
Transpose.ROTATE_270 True
Transpose.ROTATE_180 True
Transpose.FLIP_LEFT_RIGHT True
Transpose.TRANSPOSE True
Transpose.TRANSVERSE True
redone True
group True
moved True
";

/// A layer is scaled, turned, slanted and mirrored, whole or as far as it is selected, with its
/// mask, tried again and again in one step, and taken back.
#[test]
fn an_editor_scales_and_turns_a_layer() -> io::Result<()> {
    let found = printed(
        "images-editing-turns",
        include_str!("../fixtures/images/editing_turns.byn"),
        &[],
    )?;
    assert_eq!(found, TURNS);
    Ok(())
}

/// What `editing_turns.byn` prints: which part changed, how far a layer is from what it should be
/// at worst, and whether the picture is what its layers make.
const TURNS: &str = "\
(0, 0, 120, 80) (50, 40, 90, 60)
half a turn: 0
back: 0 True
again: 0
mirror: 0
twice: (28, 18, 112, 62) True
gone: True True
nothing: 0
turned: (27, 11, 73, 49) True
soft: [255 208  96 255] 116
one step: 0
two steps: 0
selected: 0 255 255 True
nothing there: (0, 0, 0, 0) 0
mask: 1.0 0.0 1.0 0.0
hidden: (29, 19, 51, 31) True
mask back: 1.0 0.0 True
after it: 0
slanted: True (0, 8, 120, 75)
horizon: True
all back: True
empty: (0, 0, 0, 0) False
";

/// Each tool that retouches leaves, a piece of the stroke at a time, what the library makes of the
/// whole stroke, only where it is selected, on a mask too, and can be taken back.
#[test]
fn an_editor_retouches() -> io::Result<()> {
    let found = printed(
        "images-editing-retouch",
        include_str!("../fixtures/images/editing_retouch.byn"),
        &[],
    )?;
    assert_eq!(found, RETOUCHES);
    Ok(())
}

/// What `editing_retouch.byn` prints: pixels copied from another tile, then for each tool whether it
/// is near the whole stroke and changed the layer, how far undo and redo miss, whether anything
/// changed outside the part it gave, and the same with a selection and on a mask.
const RETOUCHES: &str = "\
[255 128   0] [16 32 48] [16 32 48]
[  0 128 255] [16 32 48] [16 32 48]
CLONE True True 0 0 False True 0 True 0 True
  mask: True
HEAL True True 0 0 False True 0 True 0 True
  mask: True
DODGE True True 0 0 False True 0 True 0 True
  mask: True
BURN True True 0 0 False True 0 True 0 True
  mask: True
BLUR True True 0 0 False True 0 True 0 True
  mask: True
SHARPEN True True 0 0 False True 0 True 0 True
  mask: True
SMUDGE True True 0 0 False True 0 True 0 True
  mask: True
(0, 0, 0, 0) False
(0, 0, 0, 0)
(0, 0, 0, 0) 0
(42, 42, 58, 58) 0
stops is -20 to 20, not 21.0
rate is 0 to 1, not 1.5
";

/// An area is filled with a colour or a pattern, only where it is selected, on a mask, and taken
/// back.
#[test]
fn an_editor_fills_an_area() -> io::Result<()> {
    let found = printed(
        "images-editing-fills",
        include_str!("../fixtures/images/editing_fills.byn"),
        &[],
    )?;
    assert_eq!(found, FILLS);
    Ok(())
}

/// What `editing_fills.byn` prints: the red of a row through two boxes after each step.
const FILLS: &str = "\
0 255 255 0 0 255 255 0
(0, 0, 40, 20) 0 128 128 0 0 255 255 0
both 0 128 128 0 0 128 128 0
undo 0 255 255 0 0 255 255 0
selected 0 255 128 0 0 128 255 0
cleared 0 255 128 0 0 255 255 0
half 0 188 128 0 0 188 188 0
mask 0 255 128 0 0 0 0 0
ramp 1.0 True
images and selection do not match
pattern (0, 0, 40, 20) 255 0 255 0 255 0 255 0
shows through [  0   0 255]
part .............rr.....rrrrr...............
selected 255 0 255 0 0 0 0 0
outside ...rrrrr.....rrrrr.....rrrrr.....rrrrr..
mask [0.29803923 0.29803923 0.         0.        ]
RGBA;16 [65535     0     0 65535]
a tile has at least one pixel
";

/// Each program of the page on editing prints what the page says.
#[test]
fn the_page_on_editing_prints_what_it_says() -> io::Result<()> {
    page_holds(
        "image-editing",
        include_str!("../../../../docs/reference/image-editing.md"),
        45,
    )
}

/// A text stays a text through typing, a new font, moves and cuts, each written anew as if it had
/// been so from the start, and comes back when what ended it is taken back.
#[test]
fn an_editor_writes_a_text_anew() -> io::Result<()> {
    let found = printed_beside(
        "images-editing-texts",
        include_str!("../fixtures/images/editing_texts.byn"),
        &[],
        &["baryon-test.ttf"],
    )?;
    assert_eq!(found, TEXTS);
    Ok(())
}

/// What `editing_texts.byn` prints: what the chosen layer says after each step, and whether the
/// picture is the one that writing it only once gives.
const TEXTS: &str = "\
'Tycho' at (20, 30) size 32.0, Tycho True
'Tych' at (20, 30) size 32.0, Tych True
'' at (20, 30) size 32.0, Text True
'Copernicus and\\nKepler' at (20, 30) size 32.0, Copernicus and True
undo 'Tycho' at (20, 30) size 32.0, Tycho True
redo 'Copernicus and\\nKepler' at (20, 30) size 32.0, Copernicus and True
'Viola' at (20, 30) size 32.0, Viola True
'Viola' at (20, 30) size 60.0, Viola True True True
undo 'Viola' at (20, 30) size 32.0, Viola True
move 'Tycho' at (60, 10) size 32.0, Tycho True
undo 'Tycho' at (20, 30) size 32.0, Tycho True
mask 'Tycho' at (20, 30) size 32.0, Tycho
applied no text, Tycho
undo 'Tycho' at (20, 30) size 32.0, Tycho True
painted no text, Tycho
the chosen layer is no text
undo 'Tycho' at (20, 30) size 32.0, Tycho
the default font has no 'ő', U+0151: name a font file with Font.truetype
the font is not there
kept 'Tycho' at (20, 30) size 32.0, Tycho True
copy 'Tycho' at (20, 30) size 32.0, Twice
crop 'Tycho' at (10, 20) size 32.0, Tycho
mirror 'Tycho' at (180, 30) size 32.0, Tycho
undo 2 True
";

/// A step keeps only the tiles that it changed, and a tile of one colour as one pixel. Random
/// changes of layers and masks are taken back and made again all the same, and the oldest steps go
/// when all take too much memory. A clear layer takes next to none.
#[test]
fn the_steps_of_an_editor_stay_small() -> io::Result<()> {
    let found = printed(
        "images-editing-steps",
        include_str!("../fixtures/images/editing_steps.byn"),
        &[],
    )?;
    assert_eq!(found, STEPS);
    Ok(())
}

/// What `editing_steps.byn` prints: bytes and counts of steps, and how many pictures were wrong.
const STEPS: &str = "\
while it can go on: True
a fill of an empty layer: 4
a line: True
two colours: 16
True
a mask: 4
steps left: 3 5
made again: 8 36.0
the newest: False 7
steps take 0 bytes or more, not -1
wrong: 0
clear layers take memory: False
";

/// Merging layers leaves the picture as it was but for rounding, and a step brings them back.
#[test]
fn an_editor_merges_layers() -> io::Result<()> {
    let found = printed(
        "images-editing-merges",
        include_str!("../fixtures/images/editing_merges.byn"),
        &[],
    )?;
    assert_eq!(found, MERGES);
    Ok(())
}

/// What `editing_merges.byn` prints: the largest difference, and the layers after each step.
const MERGES: &str = "\
at most 6 of 255
Picture, Paint 1, Layer 1, *Layer 2
Picture, Paint 1, *Layer 1 1.0 Blend.SCREEN True
Picture, Paint 1, Layer 1, *Layer 2 True 0
*Picture True
Picture, Paint 1, Layer 1, *Layer 2 0
*Picture True
(0, 45, 160, 90)
Picture, Paint 1, Layer 1, *Layer 2
the lowest layer has none below it
a hidden layer is not merged
Picture, *Paint 1 True
Picture, Paint 1, *Vega False
";

/// A picture that is clear in part stays so in every format that has room for it.
#[test]
fn an_editor_saves_what_is_clear() -> io::Result<()> {
    let found = printed(
        "images-editing-clear",
        include_str!("../fixtures/images/editing_clear.byn"),
        &[],
    )?;
    assert_eq!(found, CLEAR);
    Ok(())
}

/// What `editing_clear.byn` prints: the mode of each file, and a solid, a half clear and a clear
/// pixel of it.
const CLEAR: &str = "\
png RGBA [255, 0, 0, 255] [255, 0, 0, 128] [0, 0, 0, 0]
PNG RGBA [255, 0, 0, 255] [255, 0, 0, 128] [0, 0, 0, 0]
tif RGBA [255, 0, 0, 255] [255, 0, 0, 128] [0, 0, 0, 0]
tiff RGBA [255, 0, 0, 255] [255, 0, 0, 128] [0, 0, 0, 0]
bmp RGBA [255, 0, 0, 255] [255, 0, 0, 128] [0, 0, 0, 0]
tga RGBA [255, 0, 0, 255] [255, 0, 0, 128] [0, 0, 0, 0]
qoi RGBA [255, 0, 0, 255] [255, 0, 0, 128] [0, 0, 0, 0]
pam RGBA [255, 0, 0, 255] [255, 0, 0, 128] [0, 0, 0, 0]
sgi RGBA [255, 0, 0, 255] [255, 0, 0, 128] [0, 0, 0, 0]
ico RGBA [255, 0, 0, 255] [255, 0, 0, 128] [0, 0, 0, 0]
gif P [255, 0, 0, 255] [255, 0, 0, 255] [0, 0, 0, 0]
jpg RGB 255
ppm RGB [255, 0, 0, 255] [188, 0, 0, 255] [0, 0, 0, 255]
xpm RGB [255, 0, 0, 255] [188, 0, 0, 255] [0, 0, 0, 255]
webp RGBA [255, 0, 0, 255] [255, 0, 0, 128] [255, 0, 0, 0]
opened: True [255, 0, 0, 128]
whole: RGB [0, 0, 255, 255]
hidden: RGBA [0, 0, 0, 0]
";

/// Groups make what `merge_layers` makes of them, layers go in and out of them, their look, mask
/// and place hold for all in them, a file keeps them, and every step on them can be taken back.
#[test]
fn an_editor_keeps_groups() -> io::Result<()> {
    let found = printed(
        "images-editing-groups",
        include_str!("../fixtures/images/editing_groups.byn"),
        &[],
    )?;
    assert_eq!(found, GROUPS);
    Ok(())
}

/// What `editing_groups.byn` prints: the layers from the lowest, each after a dot for every group
/// it lies in, and the red, green, blue and alpha of pixels.
const GROUPS: &str = "\
143 with groups, off by 0 and at most 0
layers added: True 0
the list outside: off by 0 and in a file 0
a part of it: [0, 0, 255, 255] [255, 0, 0, 255]
Picture Paint 1 *Clouds
Picture Paint 1 .Clouds *Sky True
raised into it: Picture .*Paint 1 .Clouds Sky
raised: Picture .Clouds .*Paint 1 Sky
raised: Picture .Clouds Sky *Paint 1
lowered: Picture .Clouds .*Paint 1 Sky
lowered: Picture .*Paint 1 .Clouds Sky
lowered: Picture *Paint 1 .Clouds Sky
lowered: *Paint 1 Picture .Clouds Sky
the lowest layer has none below it
the highest layer has none above it
added: Paint 1 Picture .Clouds .*Birds Sky
the group lowered: Paint 1 .Clouds .Birds *Sky Picture
copied: Paint 1 .Clouds .Birds Sky .Clouds .Birds *Sky 2 Picture
a group in a group: Paint 1 .Clouds .Birds ..Clouds ..Birds .*Sky 2 Sky Picture
its group gone: Paint 1 .Clouds .Birds .Clouds .*Birds Sky Picture
removed: *Paint 1 Picture
all back: Picture *Paint 1
again: *Paint 1 Picture
.Paint 1 .Blue *Both [255, 0, 0, 255] [0, 0, 255, 255] [0, 0, 0, 0]
half: [255, 0, 0, 128] [0, 0, 255, 128]
masked: [255, 0, 0, 128] [0, 0, 0, 0] True
painted mask: [0, 0, 255, 128]
no pixels: (0, 0, 0, 0)
a group has no pixels of its own: choose one of its layers
a group has no pixels of its own: choose one of its layers
a group has no pixels of its own: choose one of its layers
a group has no pixels of its own: choose one of its layers
copied: [255, 0, 0, 128] [0, 0, 255, 128]
moved: [255, 0, 0, 128] [0, 0, 255, 128] [0, 0, 0, 0]
and back: [255, 0, 0, 128] [0, 0, 255, 128]
undone: [255, 0, 0, 128] [0, 0, 255, 128] .Paint 1 .Blue *Both
transformed: [255, 0, 0, 128] [0, 0, 255, 128]
undone: [255, 0, 0, 128] [0, 0, 255, 128]
cropped: [255, 0, 0, 128] [0, 0, 255, 128] (6, 6)
in the file: 1 Both 2
opened: .Paint 1 .Blue *Both False 0.5
True
0
merged: *Both [255, 0, 0, 128] [0, 0, 255, 128]
the lowest layer has none below it
the chosen layer is no group
the chosen layer is no group
Picture *Paint 1 [192, 197, 205, 255]
Picture Paint 1 .Clouds *Sky [192, 197, 205, 255]
*Picture [192, 197, 205, 255]
an empty group: Picture Paint 1 Sky *Clouds
Picture Paint 1 Sky *Clouds
Picture *Paint 1 Clouds [192, 197, 205, 255]
.Picture Outer ..Paint 1 .All *Outer
.Picture *Outer
a picture has at least one layer
wrong: 0 306
a group after a layer in it: []
";
