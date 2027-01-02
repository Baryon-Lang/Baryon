//! The clipboard between two programs (roadmap 4.8.99, decision 0089), on a screen of the test's
//! own.

use super::error_report;
use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build, build_files};
use std::io::{self, BufRead, BufReader};
use std::process::{Child, Command, Stdio};

/// The colour behind what is selected of a text.
const SELECTED: [u8; 3] = [181, 208, 246];

/// Copies a text or that many bytes as a picture and waits for others to paste it, pastes both
/// kinds, or copies again right after another window did.
const CLIPBOARD: &str = r#"
import sys
import window


def described(data: Array[u8, 1] | None) -> str:
    """How long a picture is, and whether every byte is the one that was copied."""
    if data is None:
        return "no picture"
    wrong = 0
    for k in range(len(data)):
        wrong += 1 if data[k] != u8(k % 251) else 0
    return f"{len(data)} bytes, {wrong} wrong"


def main() -> Raises[None, window.WindowError | ValueError]:
    view = window.open("Clipboard", 64, 48)
    if sys.argv[1] == "paste":
        print(view.pasted_text())
        print(described(view.pasted_png()))
        return
    if sys.argv[1] == "again":
        view.copy_text("first")
        other = window.open("Other", 64, 48)
        other.copy_text("second")
        view.copy_text("third")
        # The notice that `other` took the clipboard comes only now, and is out of date.
        view.events(wait=0.5)
        print(view.pasted_text(), other.pasted_text())
        return
    if sys.argv[1] == "text":
        view.copy_text(sys.argv[2])
    else:
        size = int(sys.argv[2])
        # Every second element of an array, which does not lie side by side.
        twice: Array[u8, 1] = Array.zeros(2 * size, dtype=u8)
        for k in range(size):
            twice[2 * k] = u8(k % 251)
        view.copy_png(twice[::2])
    # Another window of the same program, which waits for no one meanwhile.
    second = window.open("Second", 64, 48)
    print(second.pasted_text(), described(second.pasted_png()), flush=True)
    while True:
        for event in view.events():
            if event.kind == window.EventKind.CLOSE:
                return
"#;

/// A text and a picture go from one program to another, whole, also when they are too large for
/// one request. What a program copied goes with it, and one that does not answer is given up. Late
/// news of another copy does not take away a newer one.
#[test]
fn programs_copy_and_paste_between_each_other() -> io::Result<()> {
    let (directory, program) = build("window-clipboard", CLIPBOARD)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let run = |words: &[&str]| {
        let mut command = Command::new(&program);
        command.args(words).env("DISPLAY", &screen.name);
        command
    };
    let paste = || run(&["paste"]).output();
    let copy = |words: &[&str]| -> io::Result<(Child, String)> {
        let mut running = run(words).stdout(Stdio::piped()).spawn()?;
        let mut line = String::new();
        if let Some(output) = running.stdout.take() {
            BufReader::new(output).read_line(&mut line)?;
        }
        Ok((running, line))
    };
    let nothing = "None\nno picture\n";
    assert_eq!(String::from_utf8_lossy(&paste()?.stdout), nothing);
    let steps = [
        (["text", "Größe 😀"], "Größe 😀", "no picture"),
        (["png", "1000"], "None", "1000 bytes, 0 wrong"),
        (["png", "3000001"], "None", "3000001 bytes, 0 wrong"),
    ];
    for (words, text, picture) in steps {
        let (mut running, own) = copy(&words)?;
        let pasted = paste()?;
        running.kill()?;
        running.wait()?;
        assert_eq!(own, format!("{text} {picture}\n"));
        assert_eq!(
            String::from_utf8_lossy(&pasted.stdout),
            format!("{text}\n{picture}\n")
        );
    }
    assert_eq!(String::from_utf8_lossy(&paste()?.stdout), nothing);
    let again = run(&["again"]).output()?;
    assert_eq!(String::from_utf8_lossy(&again.stdout), "third third\n");
    let (mut running, _) = copy(&["text", "later"])?;
    let id = running.id().to_string();
    assert!(
        Command::new("kill")
            .args(["-STOP", &id])
            .status()?
            .success()
    );
    let pasted = paste()?;
    running.kill()?;
    running.wait()?;
    let error = error_report(&pasted);
    assert!(
        error.starts_with("error: WindowError: the program that has what was copied did not"),
        "{error}"
    );
    Ok(())
}

/// Two lines of text and a number, printed whenever one changed.
const FIELDS: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Fields", 400, 200)
    first = "Größe und Farbe"
    second = ""
    number = 1.0
    before = ""
    while ui.frame():
        first = ui.text_field("First", first)
        second = ui.text_field("Second", second)
        number = ui.spin_box("Number", number, 0.0, 1000.0)
        if ui.button("Copy lines"):
            ui.view.copy_text("one\r\ntwo\tthree\x1b\x7f\n")
        now = f"{first}|{second}|{number}"
        if now != before:
            print(now)
            before = now
        for event in ui.events:
            if event.key == "escape":
                return
"#;

/// What that program prints for what the test does.
const FILLED: &str = "\
Größe und Farbe||1.0
Größe und Farbe|Größe und Farbe|1.0
Größe und Farbe|Größe und |1.0
Größe und Farbe|FarbeGröße und |1.0
Größe und Farbe|FarbeGröße und |4.0
Größe und Farbe|FarbeGröße und |42.0
Farbe|FarbeGröße und |42.0
Farbe|one two three |42.0
";

/// A line of text is selected with Shift, with Control and A, and with the mouse, and what is
/// selected is copied, cut, and pasted over. What comes from elsewhere becomes one line.
#[test]
fn a_text_field_copies_and_pastes() -> io::Result<()> {
    let (directory, program) = build("gui-clipboard", FIELDS)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .env("LC_ALL", "C.UTF-8")
        .stdout(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Fields windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // All of the first line, which Tab selects, into the second; its last word cut there and put
    // at the start.
    screen.act("key Tab key ctrl+c key Tab key ctrl+v")?;
    screen.act("key shift+Left key shift+Left key shift+Left key shift+Left key shift+Left")?;
    screen.act("key ctrl+x key Home key ctrl+v")?;
    // A number typed over the old one, which Tab selected.
    screen.act("key Tab key 4 key 2")?;
    // Pull across the first line, from its start to before its last word, and delete that.
    screen.act("mousemove 60 25 mousedown 1 mousemove 100 25 mousemove 138 25 mouseup 1")?;
    assert_eq!(wait_for(&screen, [(62, 30)], [SELECTED])?, [SELECTED]);
    screen.act("key Delete")?;
    // Lines from elsewhere, over all of the second line.
    screen.act("mousemove 40 130 click 1 key shift+Tab key shift+Tab key ctrl+a key ctrl+v")?;
    screen.act("key Escape")?;
    let output = running.wait_with_output()?;
    assert_eq!(String::from_utf8_lossy(&output.stdout), FILLED);
    Ok(())
}

/// Another program with pictures: copies a red one, or says what the one it pastes is like.
const PICTURES: &str = r#"
import sys
import window
from images import Image
from io import BytesIO


def main() -> Raises[None, window.WindowError | OSError | ValueError]:
    view = window.open("Other", 64, 48)
    if sys.argv[1] == "paste":
        data = view.pasted_png()
        if data is not None:
            picture = Image.open(BytesIO(data))
            print(picture.size, picture.mode, picture.getpixel((5, 5)))
        return
    file = BytesIO()
    Image.new("RGB", (500, 300), "red").save(file, "PNG")
    view.copy_png(file.getvalue())
    print("copied", flush=True)
    while True:
        view.events()
"#;

/// The example photo editor pastes a picture that another program copied into the middle of its
/// own, and what it copies, only what is selected, another program pastes.
#[test]
fn the_example_photo_editor_exchanges_pictures() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-exchange", EDITOR)?;
    let (_other, other) = build("window-pictures", PICTURES)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut copying = Command::new(&other)
        .arg("copy")
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .spawn()?;
    if let Some(output) = copying.stdout.take() {
        BufReader::new(output).read_line(&mut String::new())?;
    }
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name photo windowraise windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The picture, 1200 by 800, shows from column 340 to 1100 of the window: its middle is there.
    let place = [(620, 360)];
    let night = first_colors(&screen, place)?;
    screen.act("key ctrl+v")?;
    let red = [255, 0, 0];
    assert_eq!(wait_for(&screen, place, [red])?, [red], "from {night:?}");
    // Select a part of the red, and copy that.
    screen.act("mousemove 60 269 click 1 mousemove 600 340 mousedown 1 mousemove 630 370")?;
    screen.act("mouseup 1 key ctrl+c")?;
    let mut pasted = String::new();
    for _ in 0..50 {
        let output = Command::new(&other)
            .arg("paste")
            .env("DISPLAY", &screen.name)
            .output()?;
        pasted = String::from_utf8_lossy(&output.stdout).into_owned();
        if pasted.contains("RGBA") {
            break;
        }
    }
    running.kill()?;
    running.wait()?;
    copying.kill()?;
    copying.wait()?;
    assert!(pasted.ends_with("RGBA [255, 0, 0, 255]\n"), "{pasted}");
    Ok(())
}
