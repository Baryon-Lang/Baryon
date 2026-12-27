//! The clipboard between two programs (roadmap 4.8.99, decision 0089), on a screen of the test's
//! own.

use super::error_report;
use super::window::{Screen, build};
use std::io::{self, BufRead, BufReader};
use std::process::{Child, Command, Stdio};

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
