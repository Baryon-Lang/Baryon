//! The histogram of the example photo editor (`docs/examples/photo_editor`, roadmap 4.8.161).

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::io;
use std::process::Command;

/// The menu View shows the histogram, which counts what is selected alone, follows a fill, an undo
/// and a selection of the whole picture, and goes away again.
#[test]
fn the_example_photo_editor_counts_its_picture() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-counting", EDITOR)?;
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
    // The chart is at the right of the window, past the screen's edge until the window moves. The
    // places are near its foot where a dark blue is counted, and near its top where the green of
    // the yellow is.
    let places = [(389, 478), (573, 410)];
    let left = "search --name Baryon windowmove -- -785 0 sleep 0.2";
    let back = "search --name Baryon windowmove 0 0 sleep 0.2";
    screen.act(left)?;
    let hidden = [[255, 255, 255], [38, 102, 204]]; // the list of steps, its first row chosen
    assert_eq!(wait_for(&screen, places, hidden)?, hidden);
    let none = [40, 40, 40];
    let (blue, green) = ([40, 40, 215], [40, 215, 40]);
    let down = "key Down ".repeat(10);
    let toggle = format!("{back} mousemove 46 472 click 1 sleep 0.2 {down} key Return {left}");
    let fill = format!(
        "{back} key r mousemove 400 250 mousedown 1 mousemove 500 350 mouseup 1 \
         mousemove 118 22 click 1 mousemove 118 169 click 1 {left}"
    );
    let steps = [
        (toggle.as_str(), [blue, none]),
        (fill.as_str(), [none, green]),
        ("key ctrl+z", [blue, none]),
        ("key ctrl+y", [none, green]),
        ("key ctrl+a", [blue, none]),
        (toggle.as_str(), hidden),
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
