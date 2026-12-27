//! Filters that stay on a layer of an `Editor` (roadmap 4.8.12.6): through steps, moves, cuts,
//! masks and groups.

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
moved [Blur [4.0] off, Pixels [7.0]] after ['Filters', 'Filters', 'Filters', 'Move', 'Move'] True True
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
