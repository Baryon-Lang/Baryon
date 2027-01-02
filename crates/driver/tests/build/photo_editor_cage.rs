//! Bending a part of a layer by the corners of a cage in the window of the example photo editor
//! (`docs/examples/photo_editor`, roadmap 4.8.10.25).

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::photo_editor_guides::hide_rulers;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// Corners clicked around a box and closed on the first one bend nothing yet. Two of them pulled to
/// the right make the box wider. Escape puts it back, and Enter keeps it as one step.
#[test]
fn the_example_photo_editor_bends_by_a_cage() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-cage", EDITOR)?;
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
    hide_rulers(&screen)?;
    // In the box, and in it once it is wider.
    let places = [(430, 330), (550, 330)];
    let night = first_colors(&screen, places)?;
    let yellow = [255, 208, 96];
    let blue = [38, 102, 204];
    screen.act("mousemove 60 269 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 269)], [blue])?, [blue]);
    // A yellow box from 400 to 500, and then nothing selected.
    screen.act(
        "mousemove 400 300 mousedown 1 mousemove 500 360 mouseup 1 \
         mousemove 118 22 click 1 mousemove 118 169 click 1",
    )?;
    let drawn = [yellow, night[1]];
    assert_eq!(wait_for(&screen, places, drawn)?, drawn);
    screen.act("mousemove 600 440 click 1")?;
    let tool = [(240, 269)];
    let around = "mousemove 380 280 click 1 mousemove 520 280 click 1 mousemove 520 380 click 1 \
                  mousemove 380 380 click 1 mousemove 380 280 click 1";
    let pulls = "mousemove 520 280 mousedown 1 mousemove 560 280 mousemove 600 280 mouseup 1 \
                 mousemove 520 380 mousedown 1 mousemove 560 380 mousemove 600 380 mouseup 1";
    let wide = [yellow, yellow];
    for (key, kept) in [("key Escape", drawn), ("key Return", wide)] {
        // Layer, Cage.
        screen.act("mousemove 204 22 click 1 mousemove 204 433 click 1")?;
        assert_eq!(wait_for(&screen, tool, [BACKGROUND])?, [BACKGROUND]);
        screen.act(around)?;
        assert_eq!(wait_for(&screen, places, drawn)?, drawn, "nothing pulled");
        screen.act(pulls)?;
        assert_eq!(wait_for(&screen, places, wide)?, wide, "pulled");
        screen.act(key)?;
        assert_eq!(wait_for(&screen, tool, [blue])?, [blue]);
        assert_eq!(wait_for(&screen, places, kept)?, kept, "after {key}");
    }
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, places, drawn)?, drawn, "taken back");
    running.kill()?;
    running.wait()?;
    Ok(())
}
