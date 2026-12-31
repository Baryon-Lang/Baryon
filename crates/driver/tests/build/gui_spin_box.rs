//! Spin boxes, the numbers a person types or changes in steps (roadmap 4.6.10.7), used by mouse and
//! keyboard on a screen of the test's own, as `window.rs` makes one.

use super::gui::wait_for;
use super::stderr;
use super::window::{Screen, build};
use std::io;
use std::process::{Command, Stdio};

/// Shows two spin boxes and prints the program's own numbers whenever they changed, until Escape.
/// A right click sets the first one from the program.
const BOXES: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Boxes", 300, 120)
    width = 0.7
    count = 3
    before = ""
    leaving = False
    while ui.frame():
        for event in ui.events:
            if event.kind == gui.EventKind.KEY_PRESS and event.key == "escape":
                leaving = True
            if event.kind == gui.EventKind.PRESS and event.button == 3:
                width = 5.0
        width = ui.spin_box("Width", width, -2.0, 20.0, 0.1)
        count = ui.spin_box("Count", count, 1, 1000)
        now = f"{width} {count}"
        if now != before:
            print(now)
            before = now
        if leaving:
            for control in ui.controls:
                print(control.role, control.label, control.value, control.focused)
            return
"#;

/// What it prints: three steps up with the keys and one down with the mouse; the 0.9 taken out and
/// -1.5 typed, where `-` alone changes nothing; -9, which is out of the range; the program's own
/// change and a step from there; and a whole number typed past its range, stepped back, and left as
/// it is by a letter.
const USED: &str = "\
0.7 3
0.8 3
0.9 3
1.0 3
0.9 3
0.0 3
-1.0 3
-1.5 3
-1.0 3
-2.0 3
5.0 3
5.1 3
5.1 35
5.1 350
5.1 1000
5.1 999
Role.SPIN_BOX Width 5.1 False
Role.SPIN_BOX Count 999 True
";

/// Each way to change a spin box gives the number it should at each step, and no other.
#[test]
fn a_spin_box_is_typed_in_and_stepped() -> io::Result<()> {
    let (directory, program) = build("gui-spin-box", BOXES)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Boxes windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [[246, 246, 248]])?;
    screen.act("key Tab key Up key Up key Up mousemove 194 22 click 1")?;
    screen.act("key BackSpace key BackSpace key BackSpace key minus key 1 key period key 5")?;
    screen.act("key BackSpace key BackSpace key BackSpace key 9 mousemove 100 100 click 3")?;
    screen.act(
        "mousemove 226 22 click 1 key Tab key End key 5 key 0 key 0 key Down key a key Escape",
    )?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(String::from_utf8_lossy(&output.stdout), USED);
    Ok(())
}
