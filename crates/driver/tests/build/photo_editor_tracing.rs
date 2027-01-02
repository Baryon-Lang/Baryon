//! The tool Path of the example photo editor (`docs/examples/photo_editor`, roadmap 4.8.153):
//! curves that a person draws, to select inside them or to paint along them.

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// Three points, two of them pulled into curves, close into a leaf, though the hand shakes in the
/// last click. The brush goes along it, a point moves it and is let go with a change of the tool,
/// undo knows the points and the stroke apart, and Enter selects what it goes round.
#[test]
fn the_example_photo_editor_draws_paths() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-path", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    // Beside the curve's upper and its lower line, where a wide brush reaches, and in the middle.
    let places = [(460, 266), (540, 441), (500, 350)];
    let [above, below, middle] = first_colors(&screen, places)?;
    let yellow = [255, 208, 96];
    let night = [above, below, middle];
    let along = "mousemove 180 202 click 1";
    let fill = "mousemove 118 22 click 1 mousemove 118 169 click 1";
    screen.act("key b")?;
    screen.act("mousemove 400 400 mousedown 1 mousemove 400 330 mouseup 1")?;
    screen.act("mousemove 520 250 mousedown 1 mousemove 580 250 mouseup 1")?;
    screen.act(
        "mousemove 630 420 click 1 mousemove 400 400 mousedown 1 mousemove 401 402 mouseup 1",
    )?;
    screen.act("key bracketright key bracketright key bracketright key bracketright")?;
    let steps = [
        (along, [yellow, yellow, middle]),
        ("key ctrl+z", night),
        (
            "mousemove 520 250 mousedown 1 mousemove 520 150 mouseup 1",
            night,
        ),
        (along, [above, yellow, middle]),
        ("key ctrl+z", night),
        ("key ctrl+z", night),
        (along, [yellow, yellow, middle]),
        ("key ctrl+z", night),
        ("key Return", night),
        (fill, [above, below, yellow]),
        ("key ctrl+z", night),
        // The button goes up while another tool has the mouse, which then pulls no more.
        (
            "mousemove 520 250 mousedown 1 key p mouseup 1 key b mousemove 520 100 sleep 0.2 \
             key Return",
            night,
        ),
        (fill, [above, below, yellow]),
        ("key ctrl+z", night),
        // Without its first point the leaf is only a sliver at the right.
        (
            "mousemove 400 400 click 1 key Delete sleep 0.2 key Return",
            night,
        ),
        (fill, night),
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

/// A path with four points on the edge of an ellipse selects the whole ellipse along its edge, and a
/// rough selection round it draws in to the edge.
#[test]
fn the_example_photo_editor_finds_edges() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-edges", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    // In the ellipse but not between straight lines from point to point, and right beside it.
    let places = [(562, 371), (396, 325)];
    let night = first_colors(&screen, places)?;
    let yellow = [255, 208, 96];
    let white = [255, 255, 255];
    let fill = "mousemove 118 22 click 1 mousemove 118 169 click 1";
    screen.act("key e mousemove 400 250 mousedown 1 mousemove 600 400 mouseup 1")?;
    let drawn = [yellow, night[1]];
    let filled = [white, night[1]];
    let steps = [
        (fill, drawn),
        (
            "key b mousemove 500 251 click 1 mousemove 599 325 click 1 mousemove 500 399 click 1 \
             mousemove 430 378 click 1",
            drawn,
        ),
        // Along edges, and then white.
        ("mousemove 50 238 click 1 key x", drawn),
        (fill, filled),
        ("key ctrl+z", drawn),
        // Change: Fine edges.
        (
            "key e mousemove 394 244 mousedown 1 mousemove 606 406 mouseup 1 \
             mousemove 240 58 click 1 mousemove 240 253 click 1",
            drawn,
        ),
        (fill, filled),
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
