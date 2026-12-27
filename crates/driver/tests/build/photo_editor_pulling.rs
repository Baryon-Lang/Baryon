//! Pulling a layer and the sliders beside the layers of the example photo editor
//! (`docs/examples/photo_editor`, roadmap 4.8.10.27) on a large picture, which a small stand-in
//! shows while the button is down.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// In a picture of twice the size a box follows the mouse while the button is down, a guide stays
/// where it is, the box lies where it was when the button comes up, and undo brings it back in one
/// step.
#[test]
fn the_example_photo_editor_pulls_a_layer_of_a_large_picture() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-pulling", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    // The stroke, where it goes, and a place that it only passes.
    let places = [(450, 300), (450, 380), (450, 340)];
    let night = screen.colors(places)?;
    let yellow = [255, 208, 96];
    // Edit, Scale, to twice the width, which the height follows.
    screen.act("mousemove 118 22 click 1 mousemove 118 337 click 1")?;
    assert_eq!(wait_for(&screen, [(500, 300)], [BACKGROUND])?, [BACKGROUND]);
    screen.act("mousemove 140 58 click 1 key ctrl+a key 2 key 4 key 0 key 0 key Return")?;
    assert_eq!(wait_for(&screen, places, night)?, night);
    // A guide, and a stroke.
    screen.act("mousemove 600 15 mousedown 1 mousemove 600 200 mousemove 600 400 mouseup 1")?;
    let guide = [[0x2E, 0x9B, 0xFF]];
    assert_eq!(wait_for(&screen, [(600, 399)], guide)?, guide);
    let steps = [
        (
            "mousemove 400 300 mousedown 1 mousemove 500 300 mouseup 1",
            [yellow, night[1], night[2]],
        ),
        (
            "key m mousemove 450 300 mousedown 1 mousemove 450 320 mousemove 450 340",
            [night[0], night[1], yellow],
        ),
        ("mousemove 450 380", [night[0], yellow, night[2]]),
        ("mouseup 1", [night[0], yellow, night[2]]),
        ("key ctrl+z", [yellow, night[1], night[2]]),
        ("key ctrl+y", [night[0], yellow, night[2]]),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        let found = wait_for(&screen, places, expected)?;
        assert_eq!(found, expected, "after {action}");
        assert_eq!(screen.colors([(600, 399)])?, guide, "after {action}");
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// The stand-in shows a pull and an opacity as the whole picture does afterwards, and until `end`
/// the picture stays as it is.
#[test]
fn a_pull_shows_on_a_stand_in_first() -> io::Result<()> {
    let main = r##"import gui
from images import Image
from images.editing import Editor
from images.selections import Selection
from pulling import Pulling


def alike(pulling: InOut[Pulling], editor: InOut[Editor], opacity: f64) -> Raises[None, ValueError]:
    """Prints how far the stand-in is from the whole picture drawn as small."""
    view = gui.view()
    view.zoom = 0.25
    view.place = gui.Box(0.0, 0.0, 600.0, 400.0)
    look = editor.look()
    look.opacity = opacity
    before = editor.steps_made
    stand_in = pulling.small(editor, view)
    pulling.follow(stand_in, look)
    pulling.follow(stand_in, look)
    print(pulling.waits(), editor.steps_made - before, end=" ")
    pulling.end(editor)
    editor.change_look(look)
    whole = Image.fromarray(editor.flat).reduce(stand_in.step).to_array(u8).astype(i32)
    small = stand_in.editor.flat.astype(i32)
    print(pulling.waits(), stand_in.step, abs(whole - small).max() <= 2)


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (2400, 1600), "#203040"))
    editor.select(Selection.rectangle(editor.size, (600, 400, 1400, 1000)))
    editor.fill("#e0a040")
    editor.select(None)
    pulling = Pulling.first()
    print(pulling.move(editor, (90, -30)))
    print(pulling.move(editor, (-200, 120)))
    alike(pulling, editor, 1.0)
    pulling.move(editor, (0, 40))
    alike(pulling, editor, 0.4)
    alike(pulling, editor, 0.7)
    small = Editor.from_image(Image.new("RGB", (300, 200), "#203040"))
    small.fill("#e0a040")
    print(Pulling.first().move(small, (10, 20)))
"##;
    let needed = ["pulling.byn", "stand_in.byn"];
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| needed.contains(name)),
        )
        .collect();
    let directory = package("photo-pulling", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "(0, 0, 0, 0)\n(0, 0, 0, 0)\nTrue 0 False 4 True\nTrue 0 False 4 True\nFalse 0 False 4 \
         True\n(0, 0, 300, 200)\n"
    );
    Ok(())
}
