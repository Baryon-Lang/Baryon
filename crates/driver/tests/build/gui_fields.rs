//! A program that says where the person is in a text field, and asks (roadmap 4.8.204), by keyboard
//! on a screen of the test's own, as `window.rs` makes one.

use super::gui::wait_for;
use super::stderr;
use super::window::{Screen, build};
use std::io;
use std::process::{Command, Stdio};

/// Shows a text field and prints its text and where the person is in it whenever that changed.
/// Function keys select a part, go to a place and leave the field, and Escape ends the program.
const FIELD: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Fields", 300, 120)
    name = "Kepler"
    before = ""
    while ui.frame():
        for event in ui.events.copy():
            if event.kind == gui.EventKind.KEY_PRESS:
                if event.key == "f1":
                    ui.focus_field("Name", 1, 4)
                elif event.key == "f2":
                    ui.focus_field("Name", 2, 2)
                elif event.key == "f3":
                    ui.focus_field("Name")
                elif event.key == "f4":
                    ui.leave_field()
                elif event.key == "escape":
                    return
        name = ui.text_field("Name", name)
        now = f"{name} {ui.selected_in("Name")}"
        if now != before:
            print(now)
            before = now
"#;

/// What it prints: `epl` selected and typed over, the cursor put in the middle for a letter, then
/// past the end for another, one selected with Shift, and the field left, where a letter is lost.
const USED: &str = "\
Kepler None
Kepler (1, 4)
Kaer (2, 2)
Kaber (3, 3)
Kaber (5, 5)
Kaberc (6, 6)
Kaberc (6, 5)
Kaberc None
";

/// `focus_field` selects what it is told, `selected_in` says the same back and what the keys made
/// of it, and after `leave_field` the letters are the program's.
#[test]
fn a_program_goes_to_a_place_in_a_text_field() -> io::Result<()> {
    let (directory, program) = build("gui-fields", FIELD)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Fields windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [[246, 246, 248]])?;
    screen.act("key F1 key a key F2 key b key F3 key c key shift+Left key F4 key d key Escape")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(String::from_utf8_lossy(&output.stdout), USED);
    Ok(())
}
