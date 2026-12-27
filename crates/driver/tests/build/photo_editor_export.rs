//! What the example photo editor asks before it saves a PNG file (`docs/examples/photo_editor`,
//! roadmap 4.8.163), and the `OpenEXR` files that it opens and saves (roadmap 4.8.10.30).

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;
use std::time::Duration;

/// A PNG file saved with 16 colours has a palette, one in greys has one channel, and the next with
/// all colours has three. The picture in the window stays as it is.
#[test]
fn the_example_photo_editor_saves_few_colours() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-few-colours", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    let place = [(500, 300)];
    let night = screen.colors(place)?;
    let list = "mousemove 120 58 click 1 sleep 0.2";
    // The name, how to get to the colours in the list, and the kind of pixel in the file.
    let files = [
        (
            "3",
            format!("{list} {} key Return", "key Down ".repeat(4)),
            3,
        ),
        ("4", format!("{list} {} key Return", "key Up ".repeat(3)), 0),
        ("5", format!("{list} key Up key Return"), 2),
    ];
    for (key, choice, kind) in files {
        screen.act(&format!(
            "key ctrl+s sleep 0.3 key Home key {key} key Return sleep 0.5 {choice} sleep 0.5 \
             mousemove 36 94 click 1"
        ))?;
        let saved = directory.join(format!("{key}picture.png"));
        let mut waits = 0;
        while !saved.exists() && waits < 500 {
            std::thread::sleep(Duration::from_millis(20));
            waits += 1;
        }
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(std::fs::read(saved)?[25], kind, "the file {key}");
        assert_eq!(wait_for(&screen, place, night)?, night);
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// What the program below prints: how a picture of light is opened, its red on the screen, and that
/// it is saved as it was.
const LIGHT: &str = "\
RGBA;F [[  0 137 188 225]
 [  0 137 188 255]]
(2, 4, 3) True
RGB;F 0.21586053
";

/// Light opened from an `OpenEXR` file and saved again is the same, also what is brighter than
/// white.
/// It shows as sRGB in between, and a picture of 8 bits is saved as light too.
#[test]
fn the_example_photo_editor_opens_and_saves_light() -> io::Result<()> {
    let main = r##"
from export import light_of
from images import Image
from images.editing import Editor
from pictures import opened


def main() -> Raises[None, OSError | ValueError]:
    light: Array[f32, 3] = Array.zeros((2, 4, 3), f32)
    for column in range(4):
        light[:, column, :] = f32(column) * 0.25
    light[1, 3, :] = f32(12.0)
    Image.fromarray(light).save("lamp.exr")
    editor = opened("lamp.exr")
    print(editor.mode, editor.flat[:, :, 0])
    light_of(editor).save("again.exr")
    again = Image.open("again.exr").to_array(f32)
    print(again.shape, abs(again - light).max() < f32(0.00001))
    small = Editor.from_image(Image.new("RGB", (4, 4), "#808080"))
    print(light_of(small).mode, light_of(small).to_array(f32)[0, 0, 0])
"##;
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| ["export.byn", "pictures.byn"].contains(name)),
        )
        .collect();
    let directory = package("photo-light", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).current_dir(&*directory).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), LIGHT);
    Ok(())
}
