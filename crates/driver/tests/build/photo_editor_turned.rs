//! Painting in the example photo editor while the view is turned (roadmap 4.8.259), on a screen of
//! the test's own.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// A stroke stays on what it was painted on: painted with the picture turned by a quarter and by 15
/// degrees, it lies elsewhere once `!` makes the view straight, as far round the middle of the
/// picture's place, which is at (734.5, 369).
#[test]
fn the_example_photo_editor_paints_on_a_turned_view() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-turned", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    let yellow = [255, 208, 96];
    let steps = [
        // The third row of the menu, a quarter to the right, and a stroke down.
        (
            "mousemove 122 472 click 1 key Down key Down key Down key Return sleep 0.5 \
             mousemove 634 150 mousedown 1 mousemove 634 200 mousemove 634 250 mouseup 1",
            (634, 200),
        ),
        ("key exclam", (565, 469)),
        // The first row, 15 degrees.
        (
            "mousemove 122 472 click 1 key Down key Return sleep 0.5 \
             mousemove 460 300 mousedown 1 mousemove 500 300 mousemove 540 300 mouseup 1",
            (500, 300),
        ),
        ("key exclam", (490, 363)),
        // The middle button with Shift and Control goes round the middle by an eighth of a turn.
        (
            "mousemove 639 464 keydown shift keydown ctrl mousedown 2 mousemove 620 420 \
             mousemove 600 369 mouseup 2 keyup ctrl keyup shift",
            (566, 192),
        ),
        ("key exclam", (490, 363)),
    ];
    for (action, place) in steps {
        let [before] = screen.colors([place])?;
        assert_ne!(before, yellow, "before {action}");
        screen.act(action)?;
        let found = wait_for(&screen, [place], [yellow])?;
        assert_eq!(found, [yellow], "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
