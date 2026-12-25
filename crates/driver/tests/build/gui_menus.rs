//! Menus and drop-down lists (roadmap 4.6.10.8), used by mouse and keyboard on a screen of the
//! test's own, as `window.rs` makes one.

use super::gui::{BACKGROUND, wait_for};
use super::stderr;
use super::window::{Screen, build};
use std::io;
use std::process::{Command, Stdio};

/// Shows a menu and two drop-down lists over a button, and prints what was chosen and how many
/// presses of the mouse the program saw, until Escape.
const MENUS: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Menus", 320, 200)
    sizes = ["Small", "Medium", "Large"]
    many = [f"Row {k}" for k in range(30)]
    size = 1
    row = 20
    presses = 0
    leaving = False
    before = ""
    while ui.frame():
        for event in ui.events:
            if event.kind == gui.EventKind.KEY_PRESS and event.key == "escape":
                leaving = True
            if event.kind == gui.EventKind.PRESS:
                presses += 1
        done = ui.menu("File", ["Open", "Save", "Quit"])
        if done >= 0:
            print("menu", done)
        ui.beside()
        if ui.button("Below"):
            print("button")
        size = ui.drop_down("Size", sizes, size)
        row = ui.drop_down("Row", many, row)
        if ui.button("Under"):
            print("under")
        now = f"{sizes[size]} {row} {presses}"
        if now != before:
            print(now)
            before = now
        if leaving:
            for control in ui.controls:
                print(control.role, control.label, control.value, control.focused)
            return
"#;

/// What it prints. The rows of the menu lie over the first list and those of the second list over
/// the last button, neither of which may answer, and the program sees no press that was for a row.
/// The last list opens at its row, 20 of 30, and scrolls to its end. A press beside the open rows
/// closes them and does no more, so that list still has the keyboard, and four Tabs go round to the
/// first list.
const USED: &str = "\
Medium 20 0
Medium 20 1
menu 1
Medium 20 2
Small 20 2
Small 20 3
Small 29 3
Small 29 4
menu 1
Small 29 5
Role.MENU File  False
Role.BUTTON Below  False
Role.DROP_DOWN Size Small True
Role.DROP_DOWN Row Row 29 False
Role.BUTTON Under  False
";

/// Rows that open over the window are chosen by mouse and keyboard, and keep both from what lies
/// under them.
#[test]
fn menus_open_over_the_window() -> io::Result<()> {
    let (directory, program) = build("gui-menus", MENUS)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Menus windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // Open the menu and go to its second row, which turns blue, then choose it.
    screen.act("mousemove 40 22 click 1 mousemove 40 70")?;
    let blue = wait_for(&screen, [(72, 70)], [[38, 102, 204]])?;
    screen.act("click 1")?;
    screen.act("mousemove 80 58 click 1 mousemove 80 92 click 1")?;
    screen.act("mousemove 80 94 click 1 key End key Return mousemove 300 180 click 1")?;
    screen.act("key Tab key space key Down key Down key Return")?;
    screen.act("mousemove 80 94 click 1 mousemove 300 150 click 1")?;
    screen.act("key Tab key Tab key Tab key Tab key Escape")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(String::from_utf8_lossy(&output.stdout), USED);
    assert_eq!(blue, [[38, 102, 204]]);
    Ok(())
}
