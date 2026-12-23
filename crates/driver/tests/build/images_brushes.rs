//! The files behind `images.brushes` (roadmap 4.8.16): the marks of a brush and its strokes.

use super::images::printed_beside;
use std::io;

/// Marks and lines cover the areas that formulas give, and a stroke has its marks where the
/// spacing, the jitter and the dynamics put them.
#[test]
fn marks_and_strokes_are_where_they_should_be() -> io::Result<()> {
    let found = printed_beside(
        "images-brushes",
        include_str!("../fixtures/images/brushes.byn"),
        &[
            (
                "images_brushes_dabs.byn",
                include_str!("../../library/images_brushes_dabs.byn"),
            ),
            (
                "images_brushes_strokes.byn",
                include_str!("../../library/images_brushes_strokes.byn"),
            ),
        ],
        &[],
    )?;
    assert_eq!(found, MARKS);
    Ok(())
}

/// What `brushes.byn` prints.
const MARKS: &str = "\
areas over those of the formula
1: round 1.083, soft 1.112, flat 1.206, square 1.084, diamond 1.165
3.3: round 1.008, soft 1.000, flat 1.019, square 1.008, diamond 1.015
20: round 1.000, soft 1.000, flat 1.001, square 1.000, diamond 1.000
[1000, 1000, 981, 564, 75, 0]
[1000, 1000, 983, 576, 84, 0]
[1000, 1000, 926, 376, 0, 0]
strokes
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
[0, 59, 100, 100, 100, 100, 100, 100, 100, 59, 0]
[0, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0]
[0, 59, 100, 100, 100, 100, 100, 100, 100, 59, 0]
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
[0, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0]
[0, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0]
[0, 100, 100, 100, 100, 100, 100, 100, 100, 100, 0]
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
0.3 at 10: 0.300
0.3 at 10.3: 0.300
0.3 at 10.5: 0.300
1 at 10: 1.000
1 at 10.3: 1.000
1 at 10.5: 1.000
2.6 at 10: 2.600
2.6 at 10.3: 2.600
2.6 at 10.5: 2.600
9 at 10: 8.998
9 at 10.3: 8.998
9 at 10.5: 8.998
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
[0, 5, 20, 31, 31, 31, 31, 31, 20, 5, 0]
[0, 14, 26, 34, 37, 37, 37, 34, 26, 14, 0]
[0, 5, 20, 31, 31, 31, 31, 31, 20, 5, 0]
[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
marks
plain
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (16.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
size by pressure
  (0.00, 0.00) radius 0.50, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (0.80, 0.00) radius 0.68, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (1.89, 0.00) radius 0.92, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (3.37, 0.00) radius 1.26, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (5.38, 0.00) radius 1.71, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.12, 0.00) radius 2.33, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (11.84, 0.00) radius 3.16, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (16.90, 0.00) radius 4.30, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 3.79) radius 4.05, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
opacity by speed
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 0.50 by 1.00
  (16.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 0.50 by 1.00
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 0.75 by 1.00
angle by direction
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (16.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 1.57, hard 1.00, 1.00 by 1.00
aspect by tilt
  (0.00, 0.00) radius 5.00, aspect 0.01, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 0.20, angle 0.00, hard 1.00, 1.00 by 1.00
  (16.00, 0.00) radius 5.00, aspect 0.40, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
size by fade
  (0.00, 0.00) radius 2.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (3.20, 0.00) radius 2.48, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (7.17, 0.00) radius 3.08, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (12.09, 0.00) radius 3.81, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (18.19, 0.00) radius 4.73, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 5.76) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
hardness at random
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 0.30, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 0.03, 1.00 by 1.00
  (16.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 0.75, 1.00 by 1.00
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 0.00, hard 0.17, 1.00 by 1.00
flow by pressure
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 0.10
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 0.46
  (16.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 0.82
  (20.00, 4.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 0.80
spacing by fade
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.00, 2.40) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
jitter by fade
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (8.47, 0.09) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (18.16, 0.73) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (20.06, 6.59) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
another seed
  (0.00, 0.00) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (6.98, -0.45) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (16.19, -1.42) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
  (21.37, 2.40) radius 5.00, aspect 1.00, angle 0.00, hard 1.00, 1.00 by 1.00
a dot 1 nothing 0
[0, 0, 50, 100, 75, 50]
the stroke has more than a million marks
";
