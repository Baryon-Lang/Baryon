//! Retouching with a brush in the window of the example photo editor (`docs/examples/photo_editor`,
//! roadmap 4.8.85).

use super::gui::{BACKGROUND, wait_for};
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
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // In a yellow box, and where a copy of it goes.
    let places = [(480, 350), (580, 330)];
    let night = screen.colors(places)?;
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
    // Nothing selected, and the last tool of the list, which has fewer controls above it.
    screen.act("mousemove 600 440 click 1 mousemove 60 365 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 345)], [blue])?, [blue]);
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
