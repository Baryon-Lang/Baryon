//! Guides of a picture (roadmap 4.8.94): `Guides` of `images.layers`, in an `Editor` and in files.

use super::images::printed;
use std::io;

/// A place and a box snap to what is near, guides follow a picture that is cut, scaled or turned,
/// every step on them can be taken back, and an `.xcf` file keeps them.
#[test]
fn an_editor_keeps_guides() -> io::Result<()> {
    let found = printed(
        "images-editing-guides",
        include_str!("../fixtures/images/editing_guides.byn"),
        &[],
    )?;
    assert_eq!(found, GUIDES);
    Ok(())
}

/// What `editing_guides.byn` prints: places before and after, with the spacing of the grid between
/// them, the steps, the columns and the rows of the guides after each, and what is refused.
const GUIDES: &str = "\
(12.0, 21.5) 0.0 (10.0, 20.0)
(12.0, 21.5) 8.0 (10.0, 20.0)
(30.0, 40.0) 0.0 (30.0, 40.0)
(30.0, 40.0) 8.0 (32.0, 40.0)
(47.5, 17.0) 0.0 (50.0, 20.0)
(47.5, 17.0) 8.0 (50.0, 20.0)
(29.0, 23.1) 0.0 (29.0, 23.1)
(29.0, 23.1) 8.0 (32.0, 24.0)
a box: (-3.0, 2.0)
its middle: (1.0, -1.0)
on one already: (0.0, 0.0)
a box on the grid: (-1.0, -1.0)
wrong turns: 0
['Guides', 'Guides', 'Crop', 'Resize', 'Turn', 'Fill']
['[] []', '[12] []', '[12, 90] [40, 80]', '[2] [20]', '[4] [10]', '[10] [96]', '[10] [96]']
wrong: 0
a guide at column -1 is outside of the picture, 0 to 100
a guide at row 101 is outside of the picture, 0 to 80
opened: [0, 299, 300] [130] False
none: [] []
a guide at row 201 is outside of the picture, 0 to 200
[0, 299] [130] ['the guides outside of the picture'] True
lines.psd [0, 299, 300] [130] False
lines.psb [0, 299, 300] [130] False
a guide at column -1 is outside of the picture, 0 to 300
[ 77   4   8   0   0   0   0   0  36   0   0   0   1   0   0   2  64   0
   0   2  64   0   0   0   4   0   0   0   0   0   0   0  37  96   0   0
   0  37 128   0   0   0  16  64   1]
[1, 300] [] ['the guides outside of the picture']
[0, 299, 300] [130] ['the guides outside of the picture']
";
