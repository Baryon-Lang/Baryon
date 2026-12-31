//! Shapes in the example photo editor (`docs/examples/photo_editor`, roadmap 4.8.229): layers that
//! keep the path they fill.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// A path fills a layer of its own as a shape. A point of the path moves and the shape takes the
/// new path in; Fill gives it another colour, all of it, and it is still a shape, whose path comes
/// out again; undo takes back each of these.
#[test]
fn the_example_photo_editor_keeps_shapes() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-kept-shapes", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    // In the shape once its upper point is pulled up, and in it from the start.
    let places = [(505, 215), (500, 350)];
    let [above, _] = screen.colors(places)?;
    let yellow = [255, 208, 96];
    let white = [255, 255, 255];
    screen.act("key b")?;
    screen.act("mousemove 400 400 mousedown 1 mousemove 400 330 mouseup 1")?;
    screen.act("mousemove 520 250 mousedown 1 mousemove 580 250 mouseup 1")?;
    screen.act(
        "mousemove 630 420 click 1 mousemove 400 400 mousedown 1 mousemove 401 402 mouseup 1",
    )?;
    let small = [above, yellow];
    let steps = [
        // As shape.
        ("mousemove 140 274 click 1", small),
        (
            "mousemove 520 250 mousedown 1 mousemove 520 180 mouseup 1",
            small,
        ),
        // Put in shape.
        ("mousemove 190 310 click 1", [yellow, yellow]),
        ("key ctrl+z", small),
        ("key ctrl+y", [yellow, yellow]),
        // Fill, in the second colour, wherever the click is on the shape.
        (
            "key x key shift+b mousemove 500 350 click 1",
            [white, white],
        ),
        ("key ctrl+z", [yellow, yellow]),
        ("key ctrl+y", [white, white]),
        // Remove the path, take the one of the shape out, and fill it as another shape.
        (
            "key b mousemove 48 274 click 1 mousemove 60 310 click 1 key x \
             mousemove 140 274 click 1",
            [yellow, yellow],
        ),
        ("key ctrl+z", [white, white]),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
