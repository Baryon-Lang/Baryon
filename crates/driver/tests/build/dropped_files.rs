//! Files dropped on a window by another program (roadmap 4.6.6.4), on a screen of the test's own.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build, build_files};
use super::{Scratch, stderr};
use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// The program that files are dragged from.
struct Source<'a> {
    /// The screen it is on.
    screen: &'a Screen,
    /// The program, built in the directory of a test.
    program: PathBuf,
}

impl<'a> Source<'a> {
    /// Builds it in `directory` with the C compiler that links every Baryon program. The library
    /// goes by the name it has where nothing for developers is installed.
    fn build(screen: &'a Screen, directory: &Scratch) -> io::Result<Self> {
        let text = directory.join("drag_source.c");
        std::fs::write(&text, include_str!("drag_source.c"))?;
        let program = directory.join("drag_source");
        let output = Command::new("cc")
            .arg(&text)
            .arg("-o")
            .arg(&program)
            .arg("-l:libX11.so.6")
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        Ok(Self { screen, program })
    }

    /// Drops `text` of the type `kind` at `place` on the screen and gives what came of it.
    fn drop(&self, place: (i32, i32), kind: &str, text: &str) -> io::Result<String> {
        let output = Command::new(&self.program)
            .args([&place.0.to_string(), &place.1.to_string(), kind, text])
            .env("DISPLAY", &self.screen.name)
            .output()?;
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }
}

/// Prints the files of each drop until Escape comes up.
const DROPS: &str = r#"
import window


def main() -> Raises[None, window.WindowError]:
    view = window.open("Drops", 200, 100)
    while True:
        for e in view.events(20.0):
            if e.kind == window.EventKind.DROP:
                print(f"{e.x:.0f},{e.y:.0f}", e.files, flush=True)
            elif len(e.files) > 0:
                print("files without a drop")
            elif e.kind == window.EventKind.KEY_RELEASE and e.key == "escape":
                return
"#;

/// Names with spaces, accents and percent signs arrive whole, several at once and in their order.
/// What is no file of this machine is left out, and words are not taken at all.
#[test]
fn files_dropped_on_a_window_arrive() -> io::Result<()> {
    let (directory, program) = build("window-drops", DROPS)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let source = Source::build(&screen, &directory)?;
    let running = Command::new(program)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Drops windowmove 30 20 windowfocus --sync")?;
    let list = "file:///data/M%2031.fits\r\nfile:///data/%C3%A9t%C3%A9/100%25.png\r\n";
    assert_eq!(source.drop((50, 60), "text/uri-list", list)?, "dropped");
    let mixed = "https://example.org/a.png\r\nfile://localhost/b\r\nfile://elsewhere/c\r\n";
    assert_eq!(source.drop((229, 119), "text/uri-list", mixed)?, "dropped");
    assert_eq!(source.drop((50, 60), "text/plain", "words")?, "not taken");
    let nothing = "https://example.org/a.png\r\n";
    assert_eq!(source.drop((50, 60), "text/uri-list", nothing)?, "given up");
    let many = (0..1500)
        .map(|k| format!("file:///many/{k:060}\n"))
        .collect::<Vec<_>>()
        .concat();
    assert_eq!(source.drop((40, 30), "text/uri-list", &many)?, "dropped");
    screen.act("key Escape")?;
    let output = running.wait_with_output()?;
    assert_eq!(stderr(&output), "");
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], "20,40 ['/data/M 31.fits', '/data/été/100%.png']");
    assert_eq!(lines[1], "199,99 ['/b']");
    assert!(lines[2].starts_with("10,10 ['/many/000"), "{}", lines[2]);
    assert_eq!(lines[2].matches("/many/").count(), 1500);
    assert_eq!(lines.len(), 3);
    Ok(())
}

/// In the example photo editor the first picture takes the place of the sky it starts with, the
/// next ones lie on it as layers, and one that is dropped beside it opens on its own.
#[test]
fn the_example_photo_editor_opens_dropped_pictures() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-drops", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let (red, green, blue, pink) = ([160, 30, 20], [20, 140, 60], [30, 60, 170], [230, 150, 190]);
    for (name, width, color) in [
        ("red one.ppm", 900, red),
        ("green.ppm", 900, green),
        ("bl\u{e5}.ppm", 300, blue),
        ("pink.ppm", 900, pink),
    ] {
        let mut file = format!("P6\n{width} 600\n255\n").into_bytes();
        file.extend(color.repeat(width * 600));
        std::fs::write(directory.join(name), file)?;
    }
    std::fs::write(directory.join("words.txt"), "no picture")?;
    let source = Source::build(&screen, &directory)?;
    let drop = |place: (i32, i32), names: &[&str]| {
        let folder = directory.display();
        let list: Vec<String> = names
            .iter()
            .map(|name| format!("file://{folder}/{name}"))
            .collect();
        source.drop(place, "text/uri-list", &list.join("\r\n"))
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // Left of the middle of the picture, where the narrow one does not reach, and near it.
    let places = [(450, 350), (625, 350)];
    let first = drop((500, 350), &["red%20one.ppm"])?;
    let alone = wait_for(&screen, places, [red, red])?;
    let second = drop((500, 350), &["green.ppm", "words.txt", "bl%C3%A5.ppm"])?;
    let layered = wait_for(&screen, places, [green, blue])?;
    screen.act("key ctrl+z")?;
    let undone = wait_for(&screen, places, [green, green])?;
    let third = drop((100, 300), &["pink.ppm"])?;
    let beside = wait_for(&screen, places, [pink, pink])?;
    running.kill()?;
    running.wait()?;
    assert_eq!([first, second, third], ["dropped", "dropped", "dropped"]);
    assert_eq!(alone, [red, red]);
    assert_eq!(layered, [green, blue]);
    assert_eq!(undone, [green, green]);
    assert_eq!(beside, [pink, pink]);
    Ok(())
}
