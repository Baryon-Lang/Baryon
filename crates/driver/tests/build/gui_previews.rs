//! The pictures of the files in the dialog of `gui.open_file` (roadmap 4.8.203), on a screen of the
//! test's own, as `window.rs` makes one.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::{Command, Stdio};

/// Asks for a file, prints which one a picture is made of, and then what was chosen. Files called
/// `a` are red, `b` has no picture, and the others are blue at the left and green at the right.
const PREVIEWED: &str = r#"
import gui


def colored(path: str, side: int) -> Raises[Array[u8, 3], OSError | ValueError]:
    name = path.split("/")[-1].copy()
    print(name, side, flush=True)
    if name == "b.png":
        raise ValueError("it is damaged")
    made: Array[u8, 3] = Array.zeros((side, side, 3), dtype=u8)
    if name == "a.png":
        made[:, :, 0] = u8(200)
    else:
        made[:, :side // 2, 2] = u8(200)
        made[:, side // 2:, 1] = u8(100)
    return made


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Previews", 640, 400)
    path = gui.open_file(ui, folder="shots", endings=[".png"], preview=colored)
    print("none" if path is None else path.split("/")[-1])
"#;

/// Only files that show get a picture, each once, and the chosen one again for the large picture.
/// One that has none leaves the large place grey.
#[test]
fn a_dialog_shows_the_pictures_of_the_files() -> io::Result<()> {
    let (directory, program) = build("gui-previews", PREVIEWED)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let shots = directory.join("shots");
    std::fs::create_dir_all(shots.join("sub"))?;
    for name in ["a.png", "b.png", "c.png", "d.png", "e.png", "other.txt"] {
        std::fs::write(shots.join(name), "")?;
    }
    let running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Previews windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The left and the right half of the small pictures in the second and the third row, and of the
    // large one.
    let places = [
        (30, 215),
        (60, 215),
        (30, 285),
        (60, 285),
        (450, 191),
        (590, 191),
    ];
    let (paper, around, accent) = ([255; 3], [235; 3], [38, 102, 204]);
    let (red, blue, green) = ([200, 0, 0], [0, 0, 200], [0, 100, 0]);
    // The name of `b` begins at the very left, and these places are above and beside its letters.
    for (action, expected) in [
        ("mousemove 2 2", [red, red, paper, paper, around, around]),
        (
            "mousemove 300 193 click 1",
            [red, red, paper, paper, red, red],
        ),
        (
            "mousemove 300 193 click 5",
            [paper, paper, blue, green, red, red],
        ),
        (
            "mousemove 300 265 click 1",
            [paper, paper, blue, green, blue, green],
        ),
        (
            "mousemove 300 193 click 1",
            [accent, accent, blue, green, around, around],
        ),
        (
            "mousemove 300 265 click 1",
            [paper, paper, blue, green, blue, green],
        ),
    ] {
        screen.act(action)?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
    }
    screen.act("key Tab key Tab key Return")?;
    let output = running.wait_with_output()?;
    assert!(output.status.success(), "{}", stderr(&output));
    // A click may come before the picture of `b`, or after it.
    let printed = String::from_utf8_lossy(&output.stdout);
    let mut lines: Vec<_> = printed.lines().collect();
    assert_eq!(lines.pop(), Some("c.png"));
    lines.sort_unstable();
    let made = ["a.png 212"; 2].iter().chain(&["b.png 212"; 2]);
    let made: Vec<_> = made.chain(&["c.png 212"; 3]).copied().collect();
    assert_eq!(lines, made);
    Ok(())
}

/// What the program below prints: the size of each picture and its colours at a place that is clear
/// and at one that is not, and why there is none.
const EDITOR_S: &str = "\
clear.png (32, 64, 3) [153 153 153] [102 102 102] [200  40  40]
layers.xcf (32, 64, 3) [153 153 153] [102 102 102] [200  40  40]
light.exr (32, 64, 3) [188 188 188] [188 188 188] [188 188 188]
small.png (4, 6, 3)
broken.jpg has none
";

/// The example photo editor makes such pictures of all that it opens.
#[test]
fn the_example_photo_editor_shows_pictures_of_files() -> io::Result<()> {
    let main = r##"
from images import Image
from images.editing import Editor
from pathlib import Path
from pictures import preview_of


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    drawn = Image.new("RGBA", (640, 320), "#00000000")
    drawn.paste("#c82828", (320, 0, 640, 320))
    drawn.save("clear.png")
    Editor.from_image(drawn).save("layers.xcf")
    light: Array[f32, 3] = Array.fill((320, 640, 3), f32(0.5))
    Image.fromarray(light).save("light.exr")
    for name in ["clear.png", "layers.xcf", "light.exr"]:
        made = preview_of(name, 64)
        print(name, made.shape, made[1, 1, :], made[1, 9, :], made[1, 60, :])
    Image.new("RGB", (6, 4), "red").save("small.png")
    print("small.png", preview_of("small.png", 64).shape)
    Path("broken.jpg").write_text("no picture")
    try:
        preview_of("broken.jpg", 64)
    except OSError as error:
        print("broken.jpg has none")
"##;
    let mut files = EDITOR.to_vec();
    files.retain(|(name, _)| *name != "main.byn");
    files.push(("main.byn", main));
    let directory = package("photo-previews", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).current_dir(&*directory).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), EDITOR_S);
    Ok(())
}
