//! Paths of a picture in an `Editor` (roadmap 4.8.152): through steps, turns and files.

use super::images::printed;
use std::io;

/// Paths follow a picture that is cut, scaled or turned as what is painted does, every step on them
/// can be taken back, and files with layers keep them.
#[test]
fn an_editor_keeps_paths() -> io::Result<()> {
    let found = printed(
        "images-editing-paths",
        include_str!("../fixtures/images/editing_paths.byn"),
        &[],
    )?;
    assert_eq!(found, PATHS);
    Ok(())
}

/// What `editing_paths.byn` prints: the size after each turn and whether the path still lies on
/// what is painted, the steps, the paths after each, what is refused, and what two files hold.
const PATHS: &str = "\
0 (100, 80) right
1 (100, 80) right
2 (80, 100) right
3 (100, 80) right
4 (80, 100) right
5 (80, 100) right
6 (80, 100) right
7 (105, 55) right
8 (250, 120) right
9 (70, 56) right
10 (122, 110) right
['Path', 'Path', 'Crop', 'Resize', 'Fill', 'Path']
[]
[Line: M 10,10 L 60,30]
[Box: M 20,20 L 40,20 L 40,30 L 20,30 Z Line: M 10,10 L 60,30]
[Box: M 10,0 L 30,0 L 30,10 L 10,10 Z Line: M 0,-10 L 50,10]
[Box: M 20,0 L 60,0 L 60,5 L 20,5 Z Line: M 0,-5 L 100,5]
[Box: M 20,0 L 60,0 L 60,5 L 20,5 Z Line: M 0,-5 L 100,5]
[]
wrong: 0
a path must stay within 1e9 pixels of the corner 0
paths.xcf ['Leaf', 'Box'] False []
the same False
paths.psd ['Leaf', 'Box'] False []
the same False
";
