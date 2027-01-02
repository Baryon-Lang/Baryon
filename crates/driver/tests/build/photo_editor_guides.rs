//! Rulers, guides and the grid of the example photo editor (roadmap 4.8.94), on a screen of the
//! test's own.

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;
use std::time::Duration;

/// Hides the rulers by the menu View, for a test whose places were measured without them, and waits
/// until the picture reaches the corner between them and stays where it is: on a busy computer it can
/// still move by a row after that.
pub(super) fn hide_rulers(screen: &Screen) -> io::Result<()> {
    screen.act("mousemove 46 472 click 1 key Down key Return")?;
    let beside = [0x50, 0x54, 0x59];
    let found = wait_for(screen, [(345, 15)], [beside])?;
    assert_eq!(found, [beside], "the rulers stay");
    let rows: [_; 40] = std::array::from_fn(|row| (410, 200 + 6 * row));
    let mut before = screen.colors(rows)?;
    let mut alike = 0;
    for _ in 0..50 {
        std::thread::sleep(Duration::from_millis(100));
        let now = screen.colors(rows)?;
        // A busy computer can take longer than one look from one picture to the next.
        alike = if now == before { alike + 1 } else { 0 };
        if alike == 5 {
            break;
        }
        before = now;
    }
    Ok(())
}

/// Each step is an action, and the colours of the screen that follow it: on a guide at the row 300
/// of the window and some way above it.
#[test]
fn the_example_photo_editor_pulls_guides_and_snaps_to_them() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-guides", EDITOR)?;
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
    let places = [(500, 300), (500, 296), (500, 279)];
    let [on, near, far] = first_colors(&screen, places)?;
    let (blue, yellow) = ([0x2E, 0x9B, 0xFF], [255, 208, 96]);
    let hidden = [[15, 24, 65], [15, 23, 64], [14, 22, 62]];
    let steps = [
        // Out of the ruler above the picture.
        (
            "mousemove 600 15 mousedown 1 mousemove 600 200 mousemove 600 300 mouseup 1",
            [blue, near, far],
        ),
        // A stroke six pixels below it goes along it, on both sides.
        (
            "mousemove 450 306 mousedown 1 mousemove 600 306 mouseup 1",
            [blue, yellow, far],
        ),
        ("key ctrl+z", [blue, near, far]),
        // With Move it goes to another place, and beside the picture it is gone.
        (
            "key m mousemove 600 300 mousedown 1 mousemove 600 290 mousemove 600 280 mouseup 1",
            [on, near, blue],
        ),
        (
            "mousemove 600 280 mousedown 1 mousemove 600 100 mousemove 600 15 mouseup 1",
            [on, near, far],
        ),
        ("key ctrl+z", [on, near, blue]),
        // Hide guides, after which the picture lies elsewhere, and show them again.
        ("mousemove 46 472 click 1 key Down key Return", hidden),
        (
            "mousemove 46 472 click 1 key Down key Return",
            [on, near, blue],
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
