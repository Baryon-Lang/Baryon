//! Selections that an `Editor` keeps (roadmap 4.8.157): through steps, turns and files.

use super::images::printed;
use std::io;

/// What an editor keeps follows a picture that is cut, scaled or turned as a mask does, every step
/// on it can be taken back, and files with layers hold it.
#[test]
fn an_editor_keeps_selections() -> io::Result<()> {
    let found = printed(
        "images-editing-channels",
        include_str!("../fixtures/images/editing_channels.byn"),
        &[],
    )?;
    assert_eq!(found, CHANNELS);
    Ok(())
}

/// What `editing_channels.byn` prints: the steps, what is kept after each with its box and how many
/// pixels it selects, what is refused, and what two files hold.
const CHANNELS: &str = "\
wrong turns: 0
['Keep selection', 'Keep selection', 'Keep selection', 'Keep selection', 'Drop selection', 'Crop', 'Fill', 'Drop selection']
[]
[Left (100, 80) (0, 0, 50, 80) 4000]
[Left (100, 80) (0, 0, 50, 80) 4000; Top (100, 80) (0, 0, 100, 40) 4000]
[Left (100, 80) (0, 0, 50, 80) 4000; Top (100, 80) (0, 0, 100, 40) 4000; Middle (100, 80) (40, 30, 60, 50) 400]
[Left (100, 80) (0, 0, 50, 80) 4000; Top (100, 80) (0, 0, 100, 10) 1000; Middle (100, 80) (40, 30, 60, 50) 400]
[Top (100, 80) (0, 0, 100, 10) 1000; Middle (100, 80) (40, 30, 60, 50) 400]
[Top (60, 80) (0, 0, 60, 10) 600; Middle (60, 80) (20, 30, 40, 50) 400]
[Top (60, 80) (0, 0, 60, 10) 600; Middle (60, 80) (20, 30, 40, 50) 400]
[Middle (60, 80) (20, 30, 40, 50) 400]
[255   0   0] [32 64 96] 211204
wrong: 0
images and selection do not match
there is no channel Small
channels.xcf Moon (100, 80) (15, 10, 70, 45) 1512; Left (100, 80) (0, 0, 50, 80) 4000 False []
the same False
channels.psd Moon (100, 80) (15, 10, 70, 45) 1512; Left (100, 80) (0, 0, 50, 80) 4000 False []
the same False
";
