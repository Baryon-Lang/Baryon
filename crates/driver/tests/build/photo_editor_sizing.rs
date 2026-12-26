//! Sizes in the example photo editor (`docs/examples/photo_editor`, roadmap 4.8.144): a new
//! picture, a scaled one and another canvas.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// What `editor_sizing.byn` prints.
const PRINTED: &str = "\
600 800 gives 600 400
600 200 gives 300 200
1 200 gives 1 1
1 1 gives 1 1
65535 1 gives 65535 43690
65535 43690 gives 65535 43690
free 1200 5
0 (5, 4) wrw..|www..|.....|.....|
1 (5, 4) .wrw.|.www.|.....|.....|
2 (5, 4) ..wrw|..www|.....|.....|
3 (5, 4) .....|wrw..|www..|.....|
4 (5, 4) .....|.wrw.|.www.|.....|
5 (5, 4) .....|..wrw|..www|.....|
6 (5, 4) .....|.....|wrw..|www..|
7 (5, 4) .....|.....|.wrw.|.www.|
8 (5, 4) .....|.....|..wrw|..www|
0 (1, 1) w|
1 (1, 1) r|
2 (1, 1) w|
3 (1, 1) w|
4 (1, 1) w|
5 (1, 1) w|
6 (1, 1) w|
7 (1, 1) w|
8 (1, 1) w|
";

/// One side follows the other, and a picture lies on its new canvas where the person said.
#[test]
fn the_example_photo_editor_reckons_sizes() -> io::Result<()> {
    let main = include_str!("../fixtures/images/editor_sizing.byn");
    let mut files = vec![("main.byn", main)];
    files.extend(EDITOR.iter().filter(|(name, _)| *name == "sizing.byn"));
    let directory = package("photo-sizing", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), PRINTED);
    Ok(())
}

/// A person makes a new white picture beside the first, and gives it a canvas twice as wide, whose
/// edges are clear. Escape changes nothing, and neither does a size that is too large.
#[test]
fn the_example_photo_editor_changes_sizes() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-sizing", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // Near the left edge of the picture, and near its middle.
    let places = [(420, 380), (620, 380)];
    let night = screen.colors(places)?;
    let (white, clear) = ([255; 3], [0; 3]);
    let canvas = "mousemove 118 22 click 1 mousemove 118 361 click 1 sleep 0.3 \
                  mousemove 140 58 click 1 key ctrl+a";
    let steps = [
        // The questions take the place of the picture.
        ("key ctrl+n".to_owned(), [BACKGROUND; 2]),
        ("key Escape".to_owned(), night),
        ("key ctrl+n sleep 0.3 key Return".to_owned(), [white; 2]),
        (format!("{canvas} type 3840"), [BACKGROUND; 2]),
        ("key Return".to_owned(), [clear, white]),
        ("key ctrl+z".to_owned(), [white; 2]),
        // 65,535 by 1,080 is not more than 100 million pixels, and 65,535 by 9,000 is.
        (
            format!(
                "{canvas} key 6 key 5 key 5 key 3 key 5 mousemove 350 58 click 1 key ctrl+a \
                 key 9 key 0 key 0 key 0 key Return"
            ),
            [BACKGROUND; 2],
        ),
        ("key Escape".to_owned(), [white; 2]),
    ];
    for (action, expected) in steps {
        screen.act(&action)?;
        assert_eq!(wait_for(&screen, places, expected)?, expected, "{action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
