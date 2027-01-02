//! Sizes in the example photo editor (`docs/examples/photo_editor`, roadmap 4.8.144 and
//! 4.8.145): a new picture, a scaled one, another canvas, one made level, and the size in print.

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;
use std::time::Duration;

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
254 25.4 x 33.9 cm, 10.0 x 13.3 inches on paper
300 254 gives 300.00 150.00 254
150 254 gives 150.00 150.00 508
150 100 gives 762.00 762.00 100
762 100 gives 762.00 762.00 100
762 1000000 gives 1.00 1.00 76200
";

/// One side follows the other, a line says how far to turn, and a picture lies on its new canvas
/// where the person said.
#[test]
fn the_example_photo_editor_reckons_sizes() -> io::Result<()> {
    let main = include_str!("../fixtures/images/editor_sizing.byn");
    // A new size uses the filters of the layers again, so it needs nearly all of the example.
    let mut files = EDITOR.to_vec();
    files.retain(|(name, _)| *name != "main.byn");
    files.push(("main.byn", main));
    let directory = package("photo-sizing", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), PRINTED);
    Ok(())
}

/// A person makes a new white picture beside the first, and gives it a canvas twice as wide, whose
/// edges are clear, or black when asked for. Escape changes nothing, and neither does a size that
/// is too large.
#[test]
fn the_example_photo_editor_changes_sizes() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-sizing", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // Near the left edge of the picture, and near its middle.
    let places = [(420, 380), (620, 380)];
    let night = first_colors(&screen, places)?;
    let (white, clear) = ([255; 3], [153; 3]); // a square
    let canvas = "mousemove 118 22 click 1 mousemove 118 361 click 1 sleep 0.3 \
                  mousemove 140 58 click 1 key ctrl+a";
    let steps = [
        // The questions take the place of the picture.
        ("key ctrl+n".to_owned(), [BACKGROUND; 2]),
        ("key Escape".to_owned(), night),
        ("key ctrl+n sleep 0.3 key Return".to_owned(), [white; 2]),
        // What is typed takes the place of the width, without a click.
        ("key ctrl+n sleep 0.3 type 900".to_owned(), [BACKGROUND; 2]),
        ("key Return".to_owned(), [[80, 84, 89], white]),
        ("key ctrl+n sleep 0.3 key Return".to_owned(), [white; 2]),
        (format!("{canvas} type 3840"), [BACKGROUND; 2]),
        ("key Return".to_owned(), [clear, white]),
        ("key ctrl+z".to_owned(), [white; 2]),
        // The same with black as the new room, the third of the four it can be.
        (
            format!("{canvas} key 3 key 8 key 4 key 0 key Tab key Tab key Tab key Down key Down"),
            [BACKGROUND; 2],
        ),
        ("key Return".to_owned(), [[0; 3], white]),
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
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let yellow = [255, 208, 96];
    // The ends of the stroke lie 60 pixels apart in height. The turn is about the picture's middle.
    let falling = [(420, 330), (620, 390)];
    let night = first_colors(&screen, falling)?;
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

/// Size in print, the last row of the Edit menu, asks for the pixels an inch, and the saved file
/// says them: 150 an inch are 5,906 a metre in the chunk `pHYs`. Escape leaves them alone.
#[test]
fn the_example_photo_editor_sets_the_size_in_print() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-print", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let place = [(500, 300)];
    let night = first_colors(&screen, place)?;
    for (dense, key) in [("150", "Return"), ("90", "Escape")] {
        screen.act("mousemove 118 22 click 1 mousemove 118 433 click 1")?;
        wait_for(&screen, place, [BACKGROUND])?;
        screen.act(&format!("type {dense}"))?;
        screen.act(&format!("key {key}"))?;
        assert_eq!(wait_for(&screen, place, night)?, night);
    }
    screen.act("key ctrl+s sleep 0.3 key Return sleep 0.5 key Return")?;
    let saved = directory.join("picture.png");
    for _ in 0..500 {
        if saved.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(200));
    let file = std::fs::read(saved)?;
    let chunk = [b"pHYs".as_slice(), &[0, 0, 0x17, 0x12, 0, 0, 0x17, 0x12, 1]].concat();
    assert!(file.windows(chunk.len()).any(|part| part == chunk));
    running.kill()?;
    running.wait()?;
    Ok(())
}
