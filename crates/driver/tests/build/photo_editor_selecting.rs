//! The tool Select in the window of the example photo editor (`docs/examples/photo_editor`, roadmap
//! 4.8.86).

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// A free line with Shift adds to a box, one with Control takes from both, a pull inside moves what
/// is selected, and Control and I turns it round. Fill shows each time what is selected.
#[test]
fn the_example_photo_editor_joins_selections() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-selecting", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // In the box, in the triangle beside it, and in the triangle once it is moved.
    let places = [(420, 270), (600, 330), (600, 430)];
    let night = screen.colors(places)?;
    let yellow = [255, 208, 96];
    let blue = [38, 102, 204];
    screen.act("mousemove 60 269 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 269)], [blue])?, [blue]);
    let steps = [
        (
            "mousemove 400 250 mousedown 1 mousemove 500 350 mouseup 1",
            [yellow, night[1], night[2]],
        ),
        // Shape: Free line.
        (
            "mousemove 100 58 click 1 mousemove 100 133 click 1 keydown shift \
             mousemove 480 300 mousedown 1 mousemove 620 300 mousemove 620 400 mouseup 1 \
             keyup shift",
            [yellow, yellow, night[2]],
        ),
        (
            "keydown ctrl mousemove 390 240 mousedown 1 mousemove 440 240 mousemove 440 360 \
             mousemove 390 360 mouseup 1 keyup ctrl",
            [night[0], yellow, night[2]],
        ),
        (
            "mousemove 600 330 mousedown 1 mousemove 600 360 mousemove 600 390 mouseup 1",
            [night[0], night[1], yellow],
        ),
        ("key ctrl+i", [yellow, yellow, night[2]]),
        // Nothing selected is everything.
        ("mousemove 420 270 click 1", [yellow; 3]),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        // Edit, Fill.
        screen.act("mousemove 118 22 click 1 mousemove 118 169 click 1")?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
        screen.act("key ctrl+z")?;
        assert_eq!(wait_for(&screen, places, night)?, night, "taken back");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
