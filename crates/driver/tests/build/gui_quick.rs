//! What a person expects of any window's controls (roadmap 4.8.225): the number beside a slider can
//! be typed, a letter finds a row, and a double click selects a word. On a screen of the test's
//! own, as `window.rs` makes one.

use super::gui::{BACKGROUND, wait_for};
use super::stderr;
use super::window::{Screen, build};
use std::io;
use std::process::{Command, Stdio};

/// Shows a slider, a text field and a drop-down list, and prints what they give whenever it
/// changed, until F1.
const CONTROLS: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Typing", 320, 160)
    mass = 2.0
    name = "one two_2 three"
    fonts = ["Arial", "Noto Sans", "Noto Serif", "Nimbus", "Zilla"]
    font = 0
    before = ""
    leaving = False
    while ui.frame():
        for event in ui.events:
            if event.kind == gui.EventKind.KEY_PRESS and event.key == "f1":
                leaving = True
        mass = ui.slider("Mass", mass, 0.0, 10.0)
        name = ui.text_field("Name", name)
        font = ui.drop_down("Font", fonts, font)
        now = f"{mass} {name} {fonts[font]}"
        if now != before:
            print(now)
            before = now
        if leaving:
            for control in ui.controls:
                print(control.role, control.label, control.value, control.focused)
            print(ui.is_typing())
            return
"#;

/// What it prints. A click on the number selects it, so that 7.25 takes its place digit by digit;
/// Enter on the slider does the same, and 99 is out of the range. Escape gives the keyboard back to
/// the slider, which an arrow then moves. The second word gives way to x after a double click, and
/// the whole text after a triple one. N, O and T light Noto Sans, N once more the next row with an
/// N, and after Enter Z finds the last row and A, from there, the first.
const USED: &str = "\
2.0 one two_2 three Arial
7.0 one two_2 three Arial
7.2 one two_2 three Arial
7.25 one two_2 three Arial
9.0 one two_2 three Arial
10.0 one two_2 three Arial
9.9 one two_2 three Arial
9.9 one x three Arial
9.9 y Arial
9.9 y Noto Serif
9.9 y Zilla
9.9 y Arial
Role.SLIDER Mass 9.9 True
Role.TEXT_FIELD Name y False
Role.DROP_DOWN Font Arial False
True
";

/// Each of them gives what it should at each step, and no other.
#[test]
fn numbers_words_and_rows_answer_quick_ways() -> io::Result<()> {
    let (directory, program) = build("gui-quick", CONTROLS)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Typing windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    screen.act("mousemove 256 22 click 1 key 7 key period key 2 key 5 key Return")?;
    screen.act("key Return key 9 key 9 key Escape key Left")?;
    screen.act("mousemove 100 58 click --repeat 2 1 key x sleep 0.5")?;
    screen.act("click --repeat 3 1 key y")?;
    screen.act("mousemove 80 94 click 1 key n key o key t key n key Return")?;
    screen.act("sleep 0.2 key space key z key Return key space key a key Return")?;
    // From the list on to the slider and to its number.
    screen.act("key Tab key Return key F1")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(String::from_utf8_lossy(&output.stdout), USED);
    Ok(())
}
