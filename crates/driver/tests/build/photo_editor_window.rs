//! The right side of the example photo editor, single keys for its tools, and several pictures open
//! (roadmap 4.8.93), on a screen of the test's own.

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// Each step is an action, and the colours of the screen that follow it. The screen is narrower
/// than the window, so the window is pushed to the left and all columns here are 790 less than its
/// own: the picture ends at 301 and the lists begin at 310.
#[test]
fn the_example_photo_editor_lists_layers_and_steps() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-window", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    screen.act("search --name Baryon windowmove -- -790 0")?;
    // The window's own colour between the picture and the lists.
    wait_for(&screen, [(305, 20)], [BACKGROUND])?;
    let places = [(100, 300), (160, 300)];
    let [night, _] = first_colors(&screen, places)?;
    let (yellow, white, black) = ([255, 208, 96], [255; 3], [0; 3]);
    let stroke = "mousemove 60 300 mousedown 1 mousemove 200 300 mouseup 1";
    let steps = [
        (stroke, [yellow; 2]),
        // The box of the highest layer hides it, and shows it again.
        ("mousemove 325 65 click 1", [night; 2]),
        ("mousemove 325 65 click 1", [yellow; 2]),
        // The step under the two newest, after which the layer shows, and the one before it.
        ("mousemove 500 459 click 1", [yellow; 2]),
        ("mousemove 500 483 click 1", [night; 2]),
        ("mousemove 500 411 click 1", [yellow; 2]),
        // The layer pulled below the sky, and back above it.
        (
            "mousemove 420 65 mousedown 1 mousemove 421 90 mousemove 421 124 mouseup 1",
            [night; 2],
        ),
        (
            "mousemove 420 105 mousedown 1 mousemove 421 80 mousemove 421 46 mouseup 1",
            [yellow; 2],
        ),
        // Shift and E erases, X lays the second colour, which is white, and D black.
        (
            "key shift+e mousemove 100 280 mousedown 1 mousemove 100 320 mouseup 1",
            [night, yellow],
        ),
        (
            "key p key x mousemove 100 280 mousedown 1 mousemove 100 320 mouseup 1",
            [white, yellow],
        ),
        (
            "key d mousemove 160 280 mousedown 1 mousemove 160 320 mouseup 1",
            [white, black],
        ),
        // In the name of the layer the same keys are letters.
        ("mousemove 420 268 click 1 type xrd", [white, black]),
        (
            "mousemove 100 280 mousedown 1 mousemove 100 320 mouseup 1",
            [black; 2],
        ),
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

/// A second picture opens beside the first, which comes back with its steps. A picture with changes
/// closes at the second time of asking.
#[test]
fn the_example_photo_editor_holds_several_pictures() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-several", EDITOR)?;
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
    let place = [(500, 300)];
    let [night] = first_colors(&screen, place)?;
    let (yellow, white) = ([255, 208, 96], [255; 3]);
    let push = "search --name Baryon windowmove --";
    let close = "mousemove 41 22 click 1 mousemove 41 145 click 1";
    let leave =
        "key ctrl+s sleep 0.3 key ctrl+a key a period j p g key Return sleep 0.5 key Escape";
    let steps = [
        // Saved with a yellow stroke, painted over, and opened a second time as it was saved.
        (
            "mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1".to_owned(),
            yellow,
        ),
        (
            "key ctrl+s key Return sleep 0.5 key Return sleep 0.5".to_owned(),
            yellow,
        ),
        (
            "key x mousemove 500 280 mousedown 1 mousemove 500 320 mouseup 1".to_owned(),
            white,
        ),
        ("key ctrl+o type picture.png".to_owned(), white),
        ("key Return".to_owned(), yellow),
        // The photograph is chosen, not the clear layer above it, and again once a paste is undone.
        // A square shows where it is cut out.
        ("key ctrl+x".to_owned(), [102; 3]),
        ("key ctrl+z".to_owned(), yellow),
        (
            "key ctrl+c key ctrl+v sleep 0.2 key ctrl+z sleep 0.2 key ctrl+x".to_owned(),
            [102; 3],
        ),
        ("key ctrl+z".to_owned(), yellow),
        // The first of the two in the list of pictures, whose last step can be taken back.
        (
            format!("{push} -790 0 mousemove 480 22 click 1 mousemove 480 49 click 1 {push} 0 0"),
            white,
        ),
        ("key ctrl+z".to_owned(), yellow),
        ("key ctrl+z".to_owned(), night),
        // To leave the questions about a JPEG file is not to save it: Close still only says that
        // there are changes. After the key of another tool it says so again.
        (format!("{leave} sleep 0.3 {close}"), night),
        (format!("key r sleep 0.1 {close}"), night),
        (close.to_owned(), yellow),
        // The last one stays.
        (close.to_owned(), yellow),
        ("key p mousemove 500 300 click 1".to_owned(), white),
    ];
    for (action, expected) in steps {
        screen.act(&action)?;
        let found = wait_for(&screen, place, [expected])?;
        assert_eq!(found, [expected], "after {action}");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
