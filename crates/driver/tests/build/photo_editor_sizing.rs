//! Sizes in the example photo editor (`docs/examples/photo_editor`, roadmap 4.8.144 and
//! 4.8.145): a new picture, a scaled one, another canvas, and one made level.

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
line 100.0 5.0 2.86
line -100.0 -5.0 2.86
line 100.0 -5.0 -2.86
line 5.0 100.0 -2.86
line -5.0 100.0 2.86
line 0.0 -9.0 0.00
line 100.0 99.0 44.71
line 99.0 100.0 -44.71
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

/// One side follows the other, a line says how far to turn, and a picture lies on its new canvas
/// where the person said.
#[test]
fn the_example_photo_editor_reckons_sizes() -> io::Result<()> {
    let main = include_str!("../fixtures/images/editor_sizing.byn");
    let mut files = vec![("main.byn", main)];
    files.extend(
        EDITOR
            .iter()
            .filter(|(name, _)| ["sizing.byn", "straighten.byn"].contains(name)),
    );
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

/// A stroke that falls to the right is level once the picture was turned by a line along it, and
/// falls again after an undo.
#[test]
fn the_example_photo_editor_straightens() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-straighten", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let yellow = [255, 208, 96];
    // The ends of the stroke lie 60 pixels apart in height. The turn is about the picture's middle.
    let falling = [(420, 330), (620, 390)];
    let night = screen.colors(falling)?;
    screen.act("mousemove 420 330 mousedown 1 mousemove 620 390 mouseup 1")?;
    assert_eq!(wait_for(&screen, falling, [yellow; 2])?, [yellow; 2]);
    // Edit, Straighten. There the picture is larger, and any line as steep as the stroke will do.
    screen.act("mousemove 118 22 click 1 mousemove 118 385 click 1")?;
    wait_for(&screen, [(140, 200)], [[80, 84, 89]])?;
    screen.act("mousemove 300 200 mousedown 1 mousemove 400 230 mousemove 600 290 mouseup 1")?;
    screen.act("key Return")?;
    let level = [(400, 443), (580, 443)];
    assert_eq!(wait_for(&screen, level, [yellow; 2])?, [yellow; 2]);
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, falling, [yellow; 2])?, [yellow; 2]);
    assert_ne!(night, [yellow; 2]);
    running.kill()?;
    running.wait()?;
    Ok(())
}
