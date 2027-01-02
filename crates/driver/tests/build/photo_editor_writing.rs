//! The tool Write in the window of the example photo editor (`docs/examples/photo_editor`, roadmap
//! 4.8.88): a text that is changed after it was written.

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::photo_editor_guides::hide_rulers;
use super::window::{Screen, build_files};
use std::io;
use std::path::Path;
use std::process::Command;

/// The words of a text are typed anew in one step, and it takes another colour and another font.
/// A press on it pulls it, and writes no second one.
#[test]
fn the_example_photo_editor_changes_a_text() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-writing", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    // Two fonts of the test's own, which the list shows before the installed ones. The long name
    // must not widen the controls and push the picture aside.
    std::fs::create_dir(directory.join("fonts"))?;
    let font = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/images/baryon-test.ttf");
    for name in ["0test", "1test-whose-name-is-far-wider-than-the-list"] {
        std::fs::copy(&font, directory.join(format!("fonts/{name}.ttf")))?;
    }
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .env("LC_ALL", "C.UTF-8")
        .env("XDG_DATA_HOME", &*directory)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    hide_rulers(&screen)?;
    // In the stem of a T, in that of an l, in the right half of the bar of the T, and where only
    // the test's font has its l.
    let places = [(507, 340), (483, 340), (555, 245), (466, 340)];
    let sky = first_colors(&screen, places)?;
    let (yellow, black) = ([255, 208, 96], [0; 3]);
    screen.act("mousemove 100 341 click 1 mousemove 100 94 click 1")?;
    screen.act("key ctrl+a type 300")?;
    screen.act("mousemove 450 200 click 1")?;
    let written = [yellow, sky[1], yellow, sky[3]];
    assert_eq!(wait_for(&screen, places, written)?, written);
    screen.act("mousemove 100 58 click 1 key ctrl+a type ll")?;
    screen.act("key BackSpace")?;
    let typed = [sky[0], yellow, sky[2], sky[3]];
    assert_eq!(wait_for(&screen, places, typed)?, typed);
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, places, written)?, written, "one step");
    screen.act("key ctrl+y")?;
    assert_eq!(wait_for(&screen, places, typed)?, typed);
    // The palette's lower left corner is black.
    screen.act("mousemove 8 270 click 1")?;
    let recolored = [sky[0], black, sky[2], sky[3]];
    assert_eq!(wait_for(&screen, places, recolored)?, recolored);
    screen.act("mousemove 478 340 mousedown 1 mousemove 502 340 mouseup 1")?;
    let pulled = [black, sky[1], sky[2], sky[3]];
    assert_eq!(wait_for(&screen, places, pulled)?, pulled);
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, places, recolored)?, recolored);
    screen.act("mousemove 100 130 click 1 mousemove 100 181 click 1")?;
    let set = [sky[0], sky[1], sky[2], black];
    assert_eq!(wait_for(&screen, places, set)?, set);
    running.kill()?;
    running.wait()?;
    Ok(())
}
