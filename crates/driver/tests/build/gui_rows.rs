//! `ui.picture_list` and a column at a place of its own (roadmap 4.8.93), used by mouse and
//! keyboard on a screen of the test's own, as `window.rs` makes one.

use super::gui::{BACKGROUND, wait_for};
use super::stderr;
use super::window::{Screen, build};
use std::io;
use std::process::{Command, Stdio};

/// A list with room for three and a half of its five rows in a column at 150 pixels, and a button
/// to the left of it that is named after it. Prints what each turn says was done, until Escape.
const ROWS: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Rows", 400, 200)
    rows: list[gui.Row] = []
    for name, depth in [("a", 0), ("b", 0), ("c", 1), ("d", 0), ("e", 0)]:
        rows.append(gui.Row(name.copy(), depth=depth))
        red: Array[u8, 3] = Array.zeros((20, 32, 3), dtype=u8)
        red[:, :, 0] = u8(200)
        rows[-1].pictures.append(red)
        if name == "b":
            rows[-1].pictures.append(Array.fill((32, 32, 3), u8(77)))
    chosen = 0
    while ui.frame():
        ui.column(left=150.0)
        use = ui.picture_list("Rows", rows, chosen, 200.0, 142.0)
        if use.chosen != chosen:
            print("chosen", rows[use.chosen].text)
        chosen = use.chosen
        if use.picture >= 0:
            print("picture", use.picture)
        if use.switched >= 0:
            rows[use.switched].on = not rows[use.switched].on
            print("switched", rows[use.switched].text, rows[use.switched].on)
        if use.moved >= 0:
            print("moved", rows[use.moved].text, "above row", use.to, "depth", use.depth)
        ui.column(left=8.0)
        if ui.button("Left"):
            print("left")
        for event in ui.events:
            if event.kind == gui.EventKind.KEY_PRESS and event.key == "escape":
                for control in ui.controls:
                    print(control.role, control.label, control.value, control.focused)
                return
"#;

/// What it prints: a click on a row, on the second picture of another, and on a box, which leaves
/// the chosen row alone; a pull of a few pixels, which is none; one straight down and one down and
/// to the right; one beyond the end after the list is scrolled down; and then the keyboard.
const USED: &str = "\
chosen c
picture 0
chosen b
picture 1
switched a False
chosen a
moved a above row 2 depth 0
moved a above row 3 depth 2
left
chosen e
moved e above row 5 depth 0
switched e False
chosen d
chosen a
Role.LIST Rows a True
Role.BUTTON Left  False
";

/// A list with pictures says which row was chosen, switched and pulled, and draws only inside its
/// own place.
#[test]
fn rows_with_pictures_are_switched_and_pulled() -> io::Result<()> {
    let (directory, program) = build("gui-rows", ROWS)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Rows windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The second picture of "b", the paper of its box and the red picture of "d", cut off by the
    // list's edge.
    let places = [(233, 69), (160, 64), (195, 147), (195, 151)];
    let drawn = [[77; 3], [255; 3], [200, 0, 0], BACKGROUND];
    let seen = wait_for(&screen, places, drawn)?;
    screen.act("mousemove 200 109 click 1 mousemove 233 69 click 1 mousemove 165 29 click 1")?;
    screen.act("mousemove 300 29 mousedown 1 mousemove 302 31 mouseup 1")?;
    screen.act("mousemove 300 29 mousedown 1 mousemove 301 92")?;
    // The line where the row would go.
    let line = wait_for(&screen, [(340, 89)], [[28, 30, 34]])?;
    screen.act("mouseup 1 mousemove 300 29 mousedown 1 mousemove 330 125 mouseup 1")?;
    screen.act("mousemove 20 20 click 1 mousemove 300 100 click 5 click 5 click 5")?;
    screen.act("mousemove 300 130 mousedown 1 mousemove 300 190 mouseup 1")?;
    screen.act("key space key Up key Home key Escape")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(String::from_utf8_lossy(&output.stdout), USED);
    assert_eq!(seen, drawn);
    assert_eq!(line, [[28, 30, 34]]);
    Ok(())
}
