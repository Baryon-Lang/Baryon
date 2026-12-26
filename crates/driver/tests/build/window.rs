//! Windows, the mouse and the keyboard (roadmap 4.6.6), run from a Baryon program on a screen of
//! the test's own.
//!
//! `Xvfb` is an X server that keeps its screen in a file, and `xdotool` moves its mouse and
//! presses its keys. On a machine without either, each program still builds and its run without a
//! screen is still checked, but nothing opens, unless `BARYON_REQUIRE_SCREEN` is set, as Linux CI
//! sets it (roadmap 0.9.6), which makes a missing one an error. The checks of the window code's own
//! parts are unit tests of the `runtime` crate.

use super::{Scratch, baryon_build, error_report, package, stderr};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// A screen of 640 by 480 that no one sees, gone when the value is dropped.
pub(super) struct Screen {
    /// The X server.
    server: Child,
    /// Its name, for `DISPLAY`.
    pub(super) name: String,
    /// The file that holds its pixels.
    pixels: PathBuf,
}

impl Screen {
    /// Starts one that keeps its pixels in `directory`, or gives `None` on a machine without the
    /// two programs.
    pub(super) fn start(directory: &Path) -> io::Result<Option<Self>> {
        // On a Mac the windows open on the Mac's own screen, not on one of these.
        if cfg!(target_os = "macos") {
            return Ok(None);
        }
        if Command::new("xdotool").arg("--version").output().is_err() {
            return Ok(missing("xdotool"));
        }
        // The server chooses a number no other server has, and writes it once it is ready.
        // It would start anew, with its own keyboard, whenever the last program leaves it.
        let started = Command::new("Xvfb")
            .args(["-noreset", "-displayfd", "1"])
            .args(["-screen", "0", "640x480x24", "-fbdir"])
            .arg(directory)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut server) = started else {
            return Ok(missing("Xvfb"));
        };
        let mut number = String::new();
        if let Some(output) = server.stdout.take() {
            BufReader::new(output).read_line(&mut number)?;
        }
        Ok(Some(Self {
            server,
            name: format!(":{}", number.trim()),
            pixels: directory.join("Xvfb_screen0"),
        }))
    }

    /// Runs `xdotool` with `words`, separated by spaces, on the screen.
    pub(super) fn act(&self, words: &str) -> io::Result<()> {
        // `search --sync` waits for a window, which a program that failed never opens.
        let output = Command::new("timeout")
            .args(["60", "xdotool"])
            .args(words.split_whitespace())
            .env("DISPLAY", &self.name)
            .output()?;
        assert!(output.status.success(), "{words}: {}", stderr(&output));
        Ok(())
    }

    /// Gives the screen the keyboard that `keyboard` describes, by way of a file in `directory`.
    /// `Xvfb` itself needs `xkbcomp`, so it is there.
    fn use_keyboard(&self, keyboard: &str, directory: &Path) -> io::Result<()> {
        let file = directory.join("keyboard.xkb");
        std::fs::write(&file, keyboard)?;
        let output = Command::new("xkbcomp")
            .args(["-w", "0"])
            .arg(&file)
            .arg(&self.name)
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        Ok(())
    }

    /// The red, green and blue of the pixels at `places`, columns and rows of the screen.
    ///
    /// The server copies a picture into its file from the top down and answers nobody meanwhile. So
    /// this asks it a question first: a picture of which a test saw one pixel is there as a whole.
    pub(super) fn colors<const N: usize>(
        &self,
        places: [(usize, usize); N],
    ) -> io::Result<[[u8; 3]; N]> {
        self.act("getmouselocation")?;
        // The file is an X window dump: big-endian numbers, then a table of 12-byte colours, then
        // the rows, four bytes a pixel, blue first.
        let file = std::fs::read(&self.pixels)?;
        let number = |index: usize| {
            let bytes = &file[index * 4..index * 4 + 4];
            bytes
                .iter()
                .fold(0, |sum, &byte| sum << 8 | usize::from(byte))
        };
        let (header, row_bytes, colours) = (number(0), number(12), number(19));
        Ok(places.map(|(column, row)| {
            let at = header + colours * 12 + row * row_bytes + column * 4;
            [file[at + 2], file[at + 1], file[at]]
        }))
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = self.server.kill();
        let _ = self.server.wait();
    }
}

/// No screen, for want of `program`, which is an error where the tests must have one.
fn missing(program: &str) -> Option<Screen> {
    let required = std::env::var_os("BARYON_REQUIRE_SCREEN").is_some();
    assert!(!required, "`{program}` is not installed");
    None
}

/// Builds `main` as the package `name` and checks that without a screen it raises
/// `WindowError`, except on a Mac. Gives the package and the program.
pub(super) fn build(name: &str, main: &str) -> io::Result<(Scratch, PathBuf)> {
    build_files(name, &[("main.byn", main)])
}

/// [`build`] for a program of several `files`, each a name and its text.
pub(super) fn build_files(name: &str, files: &[(&str, &str)]) -> io::Result<(Scratch, PathBuf)> {
    let directory = package(name, files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    // A Mac always has a screen, on which the program would wait for a person.
    if cfg!(target_os = "macos") {
        return Ok((directory, program));
    }
    let output = Command::new(&program).env_remove("DISPLAY").output()?;
    // A machine without Xlib says so instead.
    let error = error_report(&output);
    assert!(
        error.starts_with("error: WindowError: no window: th"),
        "{error}"
    );
    Ok((directory, program))
}

/// Shows a picture, moves a part of it, and prints each event until Escape comes up.
const EVENTS: &str = r#"
import window


def main() -> Raises[None, window.WindowError | ValueError]:
    view = window.open("Nébuleuse", 200, 100)
    picture: Array[u8, 3] = Array.zeros((100, 200, 3), dtype=u8)
    for row in range(100):
        for column in range(200):
            picture[row, column, 0] = u8(column)
            picture[row, column, 1] = u8(row)
            picture[row, column, 2] = 7
    view.show(picture)
    view.show(picture[10:20, 50:60, :], left=195, top=-5)
    print(view.width, view.height, view.scale)
    last = 0.0
    while True:
        events = view.events(20.0)
        if len(events) == 0:
            print("nothing happened")
            return
        for e in events:
            if e.pen or e.pressure != 1.0 or e.tilt != 0.0 or (e.time != 0.0 and e.time < last):
                print("no mouse:", e.pen, e.pressure, e.tilt, last, e.time)
            last = max(last, e.time)
            held = ("shift+" if e.shift else "") + ("control+" if e.control else "")
            held = held + ("alt+" if e.alt else "") + ("command+" if e.command else "")
            place = f"{e.x:.0f},{e.y:.0f} {e.across:.0f},{e.down:.0f}"
            print(f"{e.kind} {place} {e.button} {held}{e.key}{e.text}", flush=True)
            if e.kind == window.EventKind.KEY_RELEASE and e.key == "escape":
                print("with times" if last > 0.0 else "without times")
                return
"#;

/// What that program prints for what the test does: where the mouse is, a new size or a scroll,
/// the button, and the key or character with the modifiers held. It says so when an event is not a
/// mouse's or comes before the last one.
const SEEN: &str = "\
200 100 1.0
FOCUS 0,0 0,0 0
MOVE 50,60 0,0 0
PRESS 50,60 0,0 1
RELEASE 50,60 0,0 1
SCROLL 50,60 0,-1 0
SCROLL 50,60 1,0 0
KEY_PRESS 50,60 0,0 0 a
TEXT 50,60 0,0 0 a
KEY_RELEASE 50,60 0,0 0 a
KEY_PRESS 50,60 0,0 0 shift
KEY_PRESS 50,60 0,0 0 shift+b
TEXT 50,60 0,0 0 shift+B
KEY_RELEASE 50,60 0,0 0 shift+shift
KEY_RELEASE 50,60 0,0 0 b
KEY_PRESS 50,60 0,0 0 control
KEY_PRESS 50,60 0,0 0 control+é
KEY_RELEASE 50,60 0,0 0 control+control
KEY_RELEASE 50,60 0,0 0 é
KEY_PRESS 50,60 0,0 0 alt
KEY_PRESS 50,60 0,0 0 alt+f5
KEY_RELEASE 50,60 0,0 0 alt+alt
KEY_RELEASE 50,60 0,0 0 f5
KEY_PRESS 50,60 0,0 0 😀
TEXT 50,60 0,0 0 😀
KEY_RELEASE 50,60 0,0 0 😀
LEAVE 400,300 0,0 0
RESIZE 0,0 300,150 0
KEY_PRESS 400,300 0,0 0 escape
KEY_RELEASE 400,300 0,0 0 escape
with times";

/// A line of the program's without the enum's name and the space that an event of no key leaves.
fn plain(line: &str) -> String {
    line.trim_start_matches("EventKind.").trim_end().to_owned()
}

/// The American keyboard with a key for `é` and one for an emoji. `xdotool` types a character that
/// the keyboard lacks by giving it a key and taking that away at once, and a program that a busy
/// machine holds up asks too late what the key was (issue #3166).
const KEYBOARD: &str = r#"xkb_keymap {
    xkb_keycodes { include "evdev+aliases(qwerty)" };
    xkb_types { include "complete" };
    xkb_compat { include "complete" };
    xkb_symbols {
        include "pc+us+inet(evdev)"
        key <AB11> { [ eacute ] };
        key <AE13> { [ U1F600 ] };
    };
};
"#;

/// Everything a person does arrives, in order and with what goes with it; the picture is on the
/// screen, its part too; and the program ends by itself.
#[test]
fn a_window_shows_a_picture_and_says_what_happens() -> io::Result<()> {
    let (directory, program) = build("window-events", EVENTS)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .env("LC_ALL", "C.UTF-8")
        // An input method that does not run: the window types without it.
        .env("XMODIFIERS", "@im=none-of-this-name")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut lines = BufReader::new(running.stdout.take().ok_or(io::ErrorKind::Other)?).lines();
    screen.act("search --sync --onlyvisible --name Nébuleuse windowfocus --sync")?;
    // The keyboard changes while the window is open, as when a person picks another layout.
    screen.use_keyboard(KEYBOARD, &directory)?;
    screen.act(
        "mousemove 50 60 click 1 click 4 click 7 key a key shift+b key ctrl+eacute key alt+F5 \
         key U1F600 mousemove 400 300",
    )?;
    screen.act("search --name Nébuleuse windowsize 300 150")?;
    // The new size is the last thing that happens before Escape.
    let mut seen = Vec::new();
    while !seen
        .last()
        .is_some_and(|line: &String| line.contains("RESIZE"))
    {
        match lines.next() {
            Some(line) => seen.push(plain(&line?)),
            None => break,
        }
    }
    // Its corner, its middle, a part drawn again, and what the window grew by.
    let colors = screen.colors([(0, 99), (120, 40), (197, 2), (250, 120)])?;
    screen.act("key Escape")?;
    for line in lines {
        seen.push(plain(&line?));
    }
    let mut error = String::new();
    if let Some(mut stream) = running.stderr.take() {
        stream.read_to_string(&mut error)?;
    }
    assert!(running.wait()?.success(), "{error}");
    assert_eq!(colors, [[0, 99, 7], [120, 40, 7], [52, 17, 7], [0, 0, 0]]);
    assert_eq!(seen.join("\n"), SEEN);
    Ok(())
}

/// A `Window` that a program makes itself, with a number no open window has.
const FORGED: &str = r#"
import window


def main() -> Raises[None, ValueError]:
    numbers: Array[f64, 1] = Array.zeros(10)
    view = window.Window(width=1, height=1, scale=1.0, _handle=4096, _numbers=numbers)
    picture: Array[u8, 3] = Array.zeros((4, 4, 3), dtype=u8)
    view.set_title("none")
    view.show(picture)
    print(len(view.events()))
    view._handle = -1
    print(len(view.events()))
"#;

/// Such a window does nothing, where the runtime once took the number for an address.
#[test]
fn a_window_with_a_made_up_number_does_nothing() -> io::Result<()> {
    let directory = package("window-forged", &[("main.byn", FORGED)])?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(&program).output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(output.stdout, b"0\n0\n");
    Ok(())
}

/// Three turns of a program with controls, which waits for no one.
const TURNS: &str = r#"
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Turns", 300, 200)
    size = 5.0
    for _ in range(3):
        if not ui.frame(wait=0.3):
            break
        ui.text("Größe")
        size = ui.slider("Size", size, 0.0, 10.0)
        ui.button("Save")
    print(size, len(ui.controls), ui.view.width, ui.view.height, ui.view.scale >= 1.0)
"#;

/// On a Mac that no one is working at, a compiled program opens a window and draws controls in it.
/// What a Mac shows and hears is tested in `crates/runtime/tests/mac_window.rs`.
#[test]
fn a_mac_shows_a_program_with_controls() -> io::Result<()> {
    let alone = ["CI", "BARYON_REQUIRE_SCREEN"];
    if !cfg!(target_os = "macos") || !alone.iter().any(|name| std::env::var_os(name).is_some()) {
        return Ok(());
    }
    let (_directory, program) = build("window-turns", TURNS)?;
    let output = Command::new(&program).output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "5.0 3 300 200 True\n"
    );
    Ok(())
}
