//! The look in print of the example photo editor (roadmap 4.8.279), on a screen of the test's own.

use super::gui::wait_for;
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// The profile in the person's own folder comes first in the list. A stroke of the brush is shown
/// as that printer prints it at once, and the next row of View brings back the colours of the
/// screen, which the stroke has kept.
#[test]
fn the_example_photo_editor_shows_the_look_in_print() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-proofing", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let profiles = directory.join(".local/share/icc");
    fs::create_dir_all(&profiles)?;
    let printer = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/images/printer.icc");
    fs::copy(printer, profiles.join("printer.icc"))?;
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("HOME", &*directory)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    // On the stroke that comes, and on the dark blue beside it.
    let places = [(520, 200), (450, 300)];
    // The rows of View are counted from the last.
    let print = format!(
        "mousemove 46 472 click 1 {} key Return",
        "key Up ".repeat(7)
    );
    let steps = [
        ("mousemove 300 300".to_owned(), [[10, 16, 49], [15, 23, 63]]),
        // "Look in print" opens its window over both places. Enter, for "Show", is only sent once
        // the window is there: a busy machine can take longer than any fixed pause.
        (print.clone(), [[246, 246, 248]; 2]),
        ("key Return".to_owned(), [[38, 37, 58], [39, 40, 67]]),
        // A broad brush.
        (
            "mousemove 200 58 click 1 mousemove 500 200 mousedown 1 mousemove 560 200 mouseup 1 \
             mousemove 300 300"
                .to_owned(),
            [[203, 182, 95], [39, 40, 67]],
        ),
        // "Look on the screen", below it.
        (print, [[255, 208, 96], [15, 23, 63]]),
    ];
    for (action, expected) in steps {
        screen.act(&action)?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}
