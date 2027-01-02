//! The split view of the example photo editor (`docs/examples/photo_editor`, roadmap 4.8.200): the
//! picture without a filter at the left of a line and with it at the right.

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// What the program below prints: for each panel and picture the colours at the two sides of the
/// line, whether the picture itself is whole, and whether the left side was taken again.
const SIDES: &str = "\
Trial [ 64 128 192] [191 127  63] True
the line at 60 [ 64 128 192] [191 127  63]
other settings [ 64 128 192] [255 255 255] False
clear [217 217 217] [72 72 72] True
hidden [ 64 128 192] [ 64 128 192]
Adjusting [ 64 128 192] [191 127  63] True
Staying [191 127  63] [ 64 128 192] True
the first filter [191 127  63] [ 64 128 192] True
none left -1
small [ 64 128 192] [191 127  63]
";

/// The left side is the picture without the filter of the panel, whichever panel shows it, and the
/// right side follows the settings. The picture itself is never the two sides.
#[test]
fn the_example_photo_editor_shows_two_sides() -> io::Result<()> {
    let main = include_str!("../fixtures/images/editor_split.byn");
    let mut files = EDITOR.to_vec();
    files.retain(|(name, _)| *name != "main.byn");
    files.push(("main.byn", main));
    let directory = package("photo-split", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), SIDES);
    Ok(())
}

/// In the window, the box beside Drop splits the picture, the mouse pulls the line, and Escape
/// shows the whole picture as it was.
#[test]
fn the_example_photo_editor_splits_the_picture_in_the_window() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-split", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("XDG_CONFIG_HOME", &*directory)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // Narrow enough that the middle of the picture's place lies on the screen. The picture moves up
    // a little then, by ten pixels.
    screen.act("search --onlyvisible --name Baryon windowsize 1000 700")?;
    let sky = first_colors(&screen, [(500, 136)])?;
    assert_eq!(wait_for(&screen, [(500, 126)], sky)?, sky);
    // Three places on one stroke of the brush.
    let places = [(410, 300), (500, 300), (590, 300)];
    let (yellow, red) = ([255, 208, 96], [255, 0, 0]);
    for (action, expected) in [
        (
            "mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1",
            [yellow; 3],
        ),
        (
            "mousemove 293 22 click 1 mousemove 293 49 click 1",
            [yellow; 3],
        ),
    ] {
        screen.act(action)?;
        assert_eq!(wait_for(&screen, places, expected)?, expected);
    }
    assert_eq!(wait_for(&screen, [(60, 126)], [[250; 3]])?, [[250; 3]]);
    let step = |action: &str, expected: [[u8; 3]; 3]| -> io::Result<()> {
        screen.act(action)?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
        Ok(())
    };
    step("mousemove 150 258 click 1 key End", [red; 3])?;
    step("mousemove 150 474 click 1", [yellow, yellow, red])?;
    let row: [_; 180] = std::array::from_fn(|k| (410 + k, 300));
    let line = screen.colors(row)?.iter().filter(|c| **c != red).count();
    let pull = format!("mousemove {} 300 mousedown 1", 410 + line);
    step(&pull, [yellow, yellow, red])?;
    step("mousemove 450 300 mouseup 1", [yellow, red, red])?;
    step("mousemove 150 474 click 1", [red; 3])?;
    step("key Escape", [yellow; 3])?;
    running.kill()?;
    running.wait()?;
    Ok(())
}
