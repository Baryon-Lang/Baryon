//! Rulers, guides and the grid of the example photo editor (roadmap 4.8.94), on a screen of the
//! test's own.

use super::gui::{BACKGROUND, wait_for};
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
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    let places = [(500, 300), (500, 296), (500, 279)];
    let [on, near, far] = screen.colors(places)?;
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

/// View puts a guide at a quarter of the picture, by a number in percent, and guides around what is
/// selected. Each is one step.
#[test]
fn the_example_photo_editor_puts_guides_at_a_number() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-guides-at", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    let blue = [0x2E, 0x9B, 0xFF];
    // A row of the picture beside the selection, on which upright guides are single places.
    let row: [_; 280] = std::array::from_fn(|column| (350 + column, 200));
    let guides = |screen: &Screen, count: usize| -> io::Result<Vec<usize>> {
        let mut found = Vec::new();
        for _ in 0..100 {
            let colors = screen.colors(row)?;
            found = (0..row.len()).filter(|&k| colors[k] == blue).collect();
            if found.len() == count {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(found)
    };
    // The keyboard is in the number, which gets another value; Enter puts the guide there.
    screen.act("mousemove 46 472 click 1 key Up key Up key Return")?;
    screen.act("sleep 0.5 key ctrl+a type 25")?;
    screen.act("key Return")?;
    let quarter = guides(&screen, 1)?;
    screen.act("mousemove 46 472 click 1 key Up key Up key Return")?;
    screen.act("sleep 0.5 key ctrl+a type 15")?;
    screen.act("key Return")?;
    let both = guides(&screen, 2)?;
    // Around a box that is selected with the key of the tool.
    screen.act("key r mousemove 540 260 mousedown 1 mousemove 600 330 mouseup 1 key p")?;
    screen.act("mousemove 46 472 click 1 key Up key Return")?;
    let around = guides(&screen, 4)?;
    let down: [_; 90] = std::array::from_fn(|row| (400, 250 + row));
    let level = screen.colors(down)?;
    let level: Vec<_> = (0..90).filter(|&k| level[k] == blue).collect();
    screen.act("key ctrl+z")?;
    let ended = guides(&screen, 2)?;
    running.kill()?;
    running.wait()?;
    assert_eq!((quarter.len(), both.len(), around.len()), (1, 2, 4));
    assert_eq!(both[1], quarter[0]);
    assert!(around[1].abs_diff(190) <= 1 && around[3].abs_diff(250) <= 1);
    assert!(level[0].abs_diff(10) <= 1 && level[1].abs_diff(80) <= 1);
    assert_eq!(ended, both);
    Ok(())
}
