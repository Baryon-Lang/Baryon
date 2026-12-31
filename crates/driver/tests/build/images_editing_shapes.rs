//! Shapes on the layers of an `Editor` (roadmap 4.8.229): added, changed, turned and lost.

use super::images::printed;
use std::io;

/// A shape is drawn again where the picture is cut or scaled evenly, or its layer is moved, and
/// becomes pixels where that cannot be; every step can be taken back; filters stay on it.
#[test]
fn an_editor_keeps_shapes() -> io::Result<()> {
    let found = printed(
        "images-editing-shapes",
        include_str!("../fixtures/images/editing_shapes.byn"),
        &[],
    )?;
    assert_eq!(found, SHAPES);
    Ok(())
}

/// What `editing_shapes.byn` prints: colour and bounds of the shape and its pixels after each
/// step, a row of pixels for each side of a line, and what is refused.
const SHAPES: &str = "\
added: #008080 20.0 10.0 60.0 40.0, (20, 10, 60, 40) [0, 128, 128, 255]
changed part (20, 10, 60, 40)
changed: #ff8000 150.0 60.0 230.0 90.0, (150, 60, 200, 90) [255, 128, 0, 255]
['Shape', 'Shape'] Card
undone: #008080 20.0 10.0 60.0 40.0, (20, 10, 60, 40) [0, 128, 128, 255]
moved back into the picture: #ff8000 90.0 60.0 170.0 90.0, (90, 60, 170, 90) [255, 128, 0, 255]
cropped: #ff8000 40.0 10.0 120.0 40.0, (40, 10, 120, 40) [255, 128, 0, 255]
scaled: #ff8000 80.0 20.0 240.0 80.0, (80, 20, 240, 80) [255, 128, 0, 255]
stretched: pixels, (79, 10, 241, 40) [255, 128, 0, 255]
in 16 bits: #ff8000 40.0 10.0 120.0 40.0, (40, 10, 120, 40) [65535, 32896, 0, 65535]
turned: pixels, (0, 0, 71, 23) [65535, 32896, 0, 65535]
painted on: pixels
undone: #ff8000 40.0 10.0 120.0 40.0
40 #ffffff everywhere 0 128 252 True
80 #ffffff everywhere 0 128 253 True
moved: pixels
StrokeSide.INSIDE True ....##rrrr##....
StrokeSide.INSIDE False ....##....##....
StrokeSide.CENTER True ...##rrrrrr##...
StrokeSide.CENTER False ...##......##...
StrokeSide.OUTSIDE True ..##rrrrrrrr##..
StrokeSide.OUTSIDE False ..##........##..
middle: [255, 0, 0, 0]
middle: [255, 0, 0, 255]
ramp moved in is the same: True
pattern moved in is the same: True
blurred: blue 20.0 20.0 40.0 40.0
the shape has filters: give what they make
red 20.0 20.0 40.0 40.0 [255, 0, 0, 255] 1
without: red 20.0 20.0 40.0 40.0, (20, 20, 40, 40) [255, 0, 0, 255]
unknown color specifier: 'no colour'
a shape without a path has no edge for a line
the scale of a pattern is 0.01 to 100, not 0.0
a line is wider than 0, not 0.0
the chosen layer is no shape
2 []
";
