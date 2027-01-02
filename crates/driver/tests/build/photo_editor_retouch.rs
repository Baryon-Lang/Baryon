//! Retouching with a brush in the window of the example photo editor (`docs/examples/photo_editor`,
//! roadmap 4.8.85 and 4.8.170).

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// Clone asks for a place to copy from, copies from there, and can be taken back. Lighter makes the
/// layer lighter under the brush alone.
#[test]
fn the_example_photo_editor_retouches() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-retouch", EDITOR)?;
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
    // In a yellow box, and where a copy of it goes.
    let places = [(480, 350), (580, 330)];
    let night = first_colors(&screen, places)?;
    let yellow = [255, 208, 96];
    let blue = [38, 102, 204];
    screen.act("mousemove 60 269 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 269)], [blue])?, [blue]);
    screen.act(
        "mousemove 400 300 mousedown 1 mousemove 500 360 mouseup 1 \
         mousemove 118 22 click 1 mousemove 118 169 click 1",
    )?;
    let drawn = [yellow, night[1]];
    assert_eq!(wait_for(&screen, places, drawn)?, drawn);
    // Nothing selected, and the last tool of the list, which has other controls above it.
    screen.act("mousemove 600 440 click 1 mousemove 60 365 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 381)], [blue])?, [blue]);
    // Without a place to copy from a click changes nothing.
    screen.act("mousemove 580 330 click 1 mousemove 450 330 keydown ctrl click 1 keyup ctrl")?;
    // The white line lies on the edge between two rows, so half of it is on the dark rim.
    let cross = [[142, 143, 145]];
    assert_eq!(wait_for(&screen, [(446, 330)], cross)?, cross);
    assert_eq!(screen.colors(places)?, drawn, "no place to copy from yet");
    let copied = [yellow; 2];
    screen.act("mousemove 576 330 mousedown 1 mousemove 584 330 mouseup 1 mousemove 700 460")?;
    assert_eq!(wait_for(&screen, places, copied)?, copied);
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, places, drawn)?, drawn);
    // Brush does: Lighter.
    screen.act("mousemove 130 129 click 1 mousemove 130 224 click 1")?;
    let gone = wait_for(&screen, [(446, 330)], [yellow])?;
    assert_eq!(gone, [yellow], "the cross is for Clone and Heal");
    screen.act("mousemove 470 350 mousedown 1 mousemove 490 350 mouseup 1")?;
    let lighter = [[255, 242, 113], night[1]];
    assert_eq!(wait_for(&screen, places, lighter)?, lighter);
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// The key W takes up Push, which takes a line along with the mouse. Grow makes it thicker the
/// longer the button is down. Each is one step.
#[test]
fn the_example_photo_editor_warps() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-warp", EDITOR)?;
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
    // On the line, beside it, and where the line is pushed to.
    let places = [(500, 300), (500, 315), (500, 330)];
    let [top, middle, low] = first_colors(&screen, places)?;
    let yellow = [255, 208, 96];
    let drawn = [yellow, middle, low];
    let steps = [
        (
            "mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1",
            drawn,
        ),
        // A wide brush.
        ("key w sleep 0.2 mousemove 230 58 click 1", drawn),
        (
            "mousemove 500 300 mousedown 1 mousemove 500 330 mouseup 1 mousemove 500 460",
            [top, middle, yellow],
        ),
        ("key ctrl+z", drawn),
        (
            "mousemove 150 130 click 1 key Down key Return sleep 0.2 \
             mousemove 500 300 mousedown 1",
            [yellow, yellow, low],
        ),
        ("mouseup 1 mousemove 500 460", [yellow, yellow, low]),
        ("key ctrl+z", drawn),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        assert_eq!(wait_for(&screen, places, expected)?, expected, "{action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
