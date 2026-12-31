//! Animations in the example photo editor (`docs/examples/photo_editor`, roadmap 4.8.239): layers
//! that show in turn, how long each does, and the file that holds them all.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;
use std::time::Duration;

/// Three pictures of one colour each, red, green and blue, for a minute each, without end.
const THREE: &[u8] = include_bytes!("../fixtures/images/three.gif");

/// An animation of a file is played with its own times, gets others for all its pictures, and is
/// saved over the file with them.
#[test]
fn the_example_photo_editor_plays_an_animation() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-playing", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let file = directory.join("three.gif");
    std::fs::write(&file, THREE)?;
    let mut running = Command::new(program)
        .arg("three.gif")
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(305, 440)], [BACKGROUND])?;
    let place = [(30, 210)];
    let (red, green, blue) = ([[255, 0, 0]], [[0, 255, 0]], [[0, 0, 255]]);
    screen.act("mousemove 293 22 click 1 sleep 0.2 mousemove 320 264 click 1")?;
    assert_eq!(wait_for(&screen, place, red)?, red);
    // The field for the time, the button that gives it to all of them, and Play.
    screen.act("mousemove 150 94 click --repeat 3 1 type 300")?;
    screen.act("mousemove 345 94 click 1 sleep 0.2 mousemove 40 166 click 1")?;
    for color in [green, blue, red] {
        assert_eq!(wait_for(&screen, place, color)?, color);
    }
    screen.act("mousemove 106 166 click 1 sleep 0.5")?;
    // The name is proposed, the file there is replaced, and the animation is asked about.
    screen.act("key ctrl+s sleep 0.5 key Return sleep 0.5 key Return sleep 0.5 key Return")?;
    let mut saved = THREE.to_vec();
    for _ in 0..250 {
        saved = std::fs::read(&file)?;
        if saved != THREE && !saved.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    running.kill()?;
    running.wait()?;
    // A minute, 6,000 hundredths, is 30 now, and nothing else is another.
    let mut wanted = THREE.to_vec();
    let mut count = 0;
    for at in 0..wanted.len() - 8 {
        if wanted[at..at + 3] == [0x21, 0xF9, 4] {
            wanted[at + 4..at + 6].copy_from_slice(&[30, 0]);
            count += 1;
        }
    }
    assert_eq!((count, saved == wanted), (3, true));
    Ok(())
}

/// Which layers make a picture of an animation, what their names say, and that new times are one
/// step.
#[test]
fn layers_make_the_pictures_of_an_animation() -> io::Result<()> {
    let main = r##"
from images import Image
from images.editing import Editor
from images.layers import Layer
from playing import Playing, is_timed, time_of, times_of, with_time


def dot(column: int, name: str) -> Raises[Layer, ValueError]:
    """A layer with one white pixel."""
    picture = Image.new("RGBA", (6, 1), "#00000000")
    picture.putpixel((column, 0), (255, 255, 255, 255))
    return Layer(picture, name=name)


def show(playing: Playing, editor: Editor) -> Raises[None, ValueError]:
    """Prints which pixels each picture has."""
    for frame in playing.frames(editor):
        alpha = frame.convert("RGBA").to_array(u8)[0, :, 3].copy()
        print("".join(["#" if alpha[k] > 0 else "." for k in range(6)]), end=" ")
    print()


def main() -> Raises[None, ValueError]:
    names = ["a", "b (combine)", "c (40 ms)", "d (Replace) (7ms)", "e (ms) (x"]
    layers = [dot(k, names[k]) for k in range(5)]
    hidden = dot(5, "f")
    hidden.visible = False
    layers.append(hidden)
    editor = Editor.from_layers(layers, (6, 1))
    playing = Playing.first()
    show(playing, editor)
    playing.adds = False
    show(playing, editor)
    print(times_of(editor), is_timed(editor))
    editor.rename_layers([with_time(layer.name, 250) for layer in editor.layers])
    print([layer.name.copy() for layer in editor.layers], editor.steps())
    editor.undo()
    print([layer.name.copy() for layer in editor.layers])
    editor.redo()
    print(times_of(editor), editor.layers[2].name)
    editor.rename_layers([layer.name.copy() for layer in editor.layers])
    print(len(editor.steps()))
    grouped = Editor.from_layers([dot(0, "a"), dot(1, "b"), dot(2, "c")], (6, 1))
    grouped.choose(2)
    grouped.add_group("both")
    print([layer.depth for layer in grouped.layers], is_timed(grouped))
    playing.adds = True
    show(playing, grouped)
    try:
        grouped.rename_layers(["one"])
    except ValueError as error:
        print(error)
    print(time_of("x (99999999ms)"), time_of("(20ms)"), with_time("(5ms) y", 30))
"##;
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| ["playing.byn", "squares.byn"].contains(name)),
        )
        .collect();
    let directory = package("photo-frames", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), FRAMES);
    Ok(())
}

/// What that program prints.
const FRAMES: &str = "\
#..... ##.... ###... ...#.. ...##.\x20
#..... ##.... ..#... ...#.. ....#.\x20
[100, 100, 40, 100, 100] True
['a (250ms)', 'b (combine) (250ms)', 'c (250ms)', 'd (Replace) (250ms)', 'e (ms) (x (250ms)', \
         'f (250ms)'] ['Names']
['a', 'b (combine)', 'c (40 ms)', 'd (Replace) (7ms)', 'e (ms) (x', 'f']
[250, 250, 250, 250, 250] c (250ms)
1
[0, 0, 1, 0] False
#..... ##.... ###...\x20
there are 4 layers, not 1
100 20 (30ms) y
";
