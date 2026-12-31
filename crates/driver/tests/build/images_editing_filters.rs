//! Filters that stay on a layer of an `Editor` (roadmap 4.8.12.6): through steps, moves, cuts,
//! masks and groups, through scaling and turning (roadmap 4.8.202), and with strokes below them
//! (roadmap 4.8.12.7); and filters that work only on the part of a layer that is not clear
//! (roadmap 4.8.217).

use super::images::printed;
use std::io;

/// Filters stay on a layer with the pixels before them, can be changed and taken away, and every
/// step on them can be taken back. What else changes the layer's pixels ends them until it is
/// undone.
#[test]
fn an_editor_keeps_filters_on_a_layer() -> io::Result<()> {
    let found = printed(
        "images-editing-filters",
        include_str!("../fixtures/images/editing_filters.byn"),
        &[],
    )?;
    assert_eq!(found, FILTERS);
    Ok(())
}

/// What `editing_filters.byn` prints: the filters of the chosen layer after each step, whether its
/// image is what they make of the pixels before them, whether those are the right ones, and what is
/// refused.
const FILTERS: &str = "\
[] after [] True
[Blur [4.0]] after ['Filters'] True True
[Blur [4.0], Pixels [7.0]] after ['Filters', 'Filters'] True
[Blur [4.0] off, Pixels [7.0]] after ['Filters', 'Filters', 'Filters'] True
undo [Blur [4.0], Pixels [7.0]] after ['Filters', 'Filters'] True True
undo [Blur [4.0]] after ['Filters'] True True
undo [] after [] True True
True
redo [Blur [4.0]] after ['Filters'] True True
redo [Blur [4.0], Pixels [7.0]] after ['Filters', 'Filters'] True True
redo [Blur [4.0] off, Pixels [7.0]] after ['Filters', 'Filters', 'Filters'] True True
True
moved 2 5 True True
undo [Blur [4.0] off, Pixels [7.0]] after ['Filters', 'Filters', 'Filters'] True True
redo True
cut [Blur [4.0] off, Pixels [7.0]] after ['Filters', 'Filters', 'Filters', 'Crop'] True
mask 2 RGBA;16
deep True RGBA;16
applied 0
undo 1 True
redo 0
painted 0
undo 1 True
turned 0
undo 1 True
removed 0 True
the other 1 True
undo 1 True
mask [2.0] True
group 1 True
11 steps back 0 True
and on True
no filters to keep: `remove_filters` takes them away
images do not match
a group has no pixels of its own: choose one of its layers
(0, 0, 0, 0)
";

/// Filters that a program asks to keep stay when the picture or a layer is scaled or turned, each
/// with the part that it changes, and what they make of the new pixels is part of that step.
#[test]
fn an_editor_keeps_filters_through_other_sizes() -> io::Result<()> {
    let found = printed(
        "images-editing-fitted",
        include_str!("../fixtures/images/editing_fitted.byn"),
        &[],
    )?;
    assert_eq!(found, FITTED);
    Ok(())
}

/// What `editing_fitted.byn` prints: after each step the size, the filters of both layers, the box
/// of the part that the blur changes and whether each layer shows what its filters make.
const FITTED: &str = "\
begun (60, 40) Blur[4.0] in (0, 0, 30, 40) of (60, 40) True; Negative[] True; 4 steps
scaled (30, 20) Blur[4.0] in (0, 0, 16, 20) of (30, 20) False; Negative[] False; 5 steps
used again (30, 20) Blur[2.0] in (0, 0, 16, 20) of (30, 20) True; Negative[] True; 5 steps
undo (60, 40) Blur[4.0] in (0, 0, 30, 40) of (60, 40) True; Negative[] True; 5 steps
True
redo (30, 20) Blur[2.0] in (0, 0, 16, 20) of (30, 20) True; Negative[] True; 5 steps
mirrored (30, 20) Blur[2.0] in (14, 0, 30, 20) of (30, 20) True; Negative[] True; 6 steps
turned (20, 30) Blur[2.0] in (0, 0, 20, 16) of (20, 30) True; Negative[] True; 7 steps
straightened (13, 20) Blur[2.0] in (0, 0, 13, 13) of (13, 20) True; Negative[] True; 8 steps
three undone (30, 20) Blur[2.0] in (0, 0, 16, 20) of (30, 20) True; Negative[] True; 8 steps
a layer (30, 20) Blur[0.5] in (0, 0, 5, 20) of (30, 20) True; Negative[] True; 6 steps
moved (30, 20) Blur[0.5] in (3, 2, 8, 20) of (30, 20) False; Negative[] True; 7 steps
both undone (30, 20) Blur[2.0] in (0, 0, 16, 20) of (30, 20) True; Negative[] True; 7 steps
another layer (30, 20) Blur[2.0] in (0, 0, 8, 20) of (30, 20) False; Negative[] True; 7 steps
not kept (30, 20) True; Negative[] True; 6 steps
only a part (30, 20) True; Negative[] True; 6 steps
pixels (60, 40) True; True; 6 steps
images and selection do not match
a group (40, 40) Blur[1.0] True; Negative[] True; 7 steps
undone (40, 40) Blur[2.0] True; Negative[] True; 7 steps
";

/// A stroke, a fill and `replace` after `lift_filters` change the pixels below the filters as they
/// change a layer without any, in one step that can be taken back and made again.
#[test]
fn an_editor_paints_below_the_filters_of_a_layer() -> io::Result<()> {
    let found = printed(
        "images-editing-below",
        include_str!("../fixtures/images/editing_below.byn"),
        &[],
    )?;
    assert_eq!(found, BELOW);
    Ok(())
}

/// `lift_filters(refresh=False)` leaves the picture as it is, and each way on from there, such as
/// putting the filters back, `undo` or another step, shows the same as with the picture put
/// together at once. What is saved in the middle of the stroke is right too.
#[test]
fn an_editor_shows_filters_until_a_stroke_ends() -> io::Result<()> {
    let found = printed(
        "images-editing-late",
        include_str!("../fixtures/images/editing_late.byn"),
        &[],
    )?;
    assert_eq!(found, LATE);
    Ok(())
}

/// What `editing_late.byn` prints: whether the ways on are right in two depths, for a layer as it
/// is, with a shadow, and partly outside of the picture; then `picture`, four files, a line
/// around what is selected, and going back and forth over four strokes.
const LATE: &str = "\
RGBA all ways on are right
RGBA;16 all ways on are right
picture True
png True
jpg True
xcf True
psd True
still late True True
selected True
3 True True
2 True True
1 True True
0 True True
4 True True
1 True True
3 True True
";

/// What `editing_below.byn` prints: for each of six changes in two depths what the step is called,
/// how many steps it made, the part that lifting the filters changed, and whether each of the
/// layer, its look, and both after `undo` and `redo` is right. Then a large layer, other steps
/// between, and a layer with edges of its own.
const BELOW: &str = "\
0 Stroke 1 (0, 0, 90, 60) True True True True True True True True
1 Stroke 1 (0, 0, 90, 60) True True True True True True True True
2 Stroke 1 (0, 0, 90, 60) True True True True True True True True
3 Fill 1 (0, 0, 90, 60) True True True True True True True True
4 Replace 1 (0, 0, 90, 60) True True True True True True True True
5 Replace 1 (0, 0, 90, 60) True True True True True True True True
0 False
0 Stroke 1 (0, 0, 90, 60) True True True True True True True True
1 Stroke 1 (0, 0, 90, 60) True True True True True True True True
2 Stroke 1 (0, 0, 90, 60) True True True True True True True True
3 Fill 1 (0, 0, 90, 60) True True True True True True True True
4 Replace 1 (0, 0, 90, 60) True True True True True True True True
5 Replace 1 (0, 0, 90, 60) True True True True True True True True
0 False
memory True [  0 255 255]
left False 0 4
back 1 True
twice (0, 0, 0, 0) 3
mask (0, 0, 0, 0) 3
without (0, 0, 0, 0) False
(10, 15) (20, 10) [  0   0 128 255] True
(0, 0) (60, 40) [  0   0 128 104] True
(10, 15) (20, 10)
";

/// A blur or a shadow of a few pixels on a large clear layer works on the part around them and
/// shows what it does on all of the layer, and typing in a text with one redraws only that part.
#[test]
fn a_filter_works_on_the_part_that_is_not_clear() -> io::Result<()> {
    let found = printed(
        "images-filters-of-a-part",
        include_str!("../fixtures/images/filters_of_a_part.byn"),
        &[],
    )?;
    assert_eq!(found, PARTS);
    Ok(())
}

/// What `filters_of_a_part.byn` prints: whether each filter shows the same on a part, what an
/// empty layer and one with pixels at an edge give, a wrong setting, and for each text whether the
/// part that changed ends close to the letters and the picture is right.
const PARTS: &str = "\
RGBA gegl:gaussian-blur True
RGBA gegl:gaussian-blur True
RGBA gegl:box-blur True
RGBA gegl:motion-blur-linear True
RGBA gegl:dropshadow True
RGBA;16 gegl:gaussian-blur True
RGBA;16 gegl:gaussian-blur True
RGBA;16 gegl:box-blur True
RGBA;16 gegl:motion-blur-linear True
RGBA;16 gegl:dropshadow True
LA gegl:gaussian-blur True
LA gegl:gaussian-blur True
LA gegl:box-blur True
LA gegl:motion-blur-linear True
LA gegl:dropshadow True
True
(0, 321, 29, 340)
a setting is 0 to 10000, not -1.0
Moon True True True True True
Mo True True True True True
 True True True True True
(0, 0, 0, 0)
True
";

/// A layer whose mask is chosen keeps its filters or its text through a scaling and through undo,
/// as any other does (issue #3801).
#[test]
fn a_masked_layer_keeps_its_filters_when_it_is_turned() -> io::Result<()> {
    let found = printed(
        "images-editing-masked-turns",
        include_str!("../fixtures/images/editing_masked_turns.byn"),
        &[],
    )?;
    let expected = "\
turned 0 True
undone 1
scaled 1
a turned text is one True
and before True
";
    assert_eq!(found, expected);
    Ok(())
}
