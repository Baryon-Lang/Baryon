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

/// What a layer has outside of the picture comes in with a pull, the handles and filters, in the
/// stand-in as in the picture, and a smaller canvas loses nothing of it.
#[test]
fn the_example_photo_editor_works_on_layers_larger_than_the_picture() -> io::Result<()> {
    let mut files = EDITOR.to_vec();
    files.retain(|(name, _)| *name != "main.byn");
    files.push((
        "main.byn",
        include_str!("../fixtures/images/editor_larger.byn"),
    ));
    let directory = package("photo-larger", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), LARGER);
    Ok(())
}

/// What `editor_larger.byn` prints.
const LARGER: &str = "\
whole: (-1800, 0)
frame: True
pulled: 4 True [ 64 192 192] (-100, 300, 5300, 1100)
handles: (-1800.0, 200.0, 3600.0, 1000.0)
scaled: 4 True [32 48 64] (449, 200, 3151, 1000)
whirl_and_pinch: 4 True [ 64 192 192] (-1800, 153, 3600, 1047)
  moved: [ 64 192 192]
negative: 4 True [191  63  63] (-1800, 200, 3600, 1000)
  moved: [191  63  63]
again: (-1800, 0) (5400, 1200)
off: [ 64 192 192]
smaller: (600, 400) (-2400, -200, 3000, 600)
as before: (1800, 1200) (-1800, 200, 3600, 1000)
no frame: 0
";

/// A stroke that is pulled half out of the picture gets a dashed frame, and loses it when undo
/// takes it back.
#[test]
fn the_example_photo_editor_frames_a_layer_that_reaches_out() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-frame", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let places = [(420, 300), (490, 300)];
    let night = screen.colors(places)?;
    let yellow = [255, 208, 96];
    screen.act("mousemove 400 300 mousedown 1 mousemove 500 300 mouseup 1 key m")?;
    assert_eq!(wait_for(&screen, places, [yellow; 2])?, [yellow; 2]);
    // As many pixels in the row above the stroke as a dash and a gap have.
    let above: [(usize, usize); 12] = std::array::from_fn(|k| (400 + k, 294));
    let dashes = |screen: &Screen| -> io::Result<usize> {
        let row = screen.colors(above)?;
        Ok(row
            .iter()
            .filter(|&&color| color == [0xE8, 0xC0, 0x20])
            .count())
    };
    assert_eq!(dashes(&screen)?, 0);
    let pull = "mousemove 450 300 mousedown 1 mousemove 400 300 mousemove 380 300 mouseup 1";
    let pulled = [yellow, night[1]];
    screen.act(pull)?;
    assert_eq!(wait_for(&screen, places, pulled)?, pulled);
    assert!((6..=7).contains(&dashes(&screen)?));
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, places, [yellow; 2])?, [yellow; 2]);
    assert_eq!(dashes(&screen)?, 0);
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// A pull takes the stroke under the mouse though the layer of another is chosen, and with Shift
/// the chosen one.
#[test]
fn the_example_photo_editor_pulls_what_is_under_the_mouse() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-under", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let yellow = [255, 208, 96];
    // Where the stroke of the first layer is and goes, and the same of the second.
    let places = [(400, 200), (400, 260), (400, 340), (400, 400)];
    let night = screen.colors(places)?;
    screen.act("mousemove 380 200 mousedown 1 mousemove 420 200 mouseup 1")?;
    // Layer, New.
    screen.act("mousemove 204 22 click 1 key Home key Return")?;
    screen.act("mousemove 380 340 mousedown 1 mousemove 420 340 mouseup 1")?;
    let painted = [yellow, night[1], yellow, night[3]];
    assert_eq!(wait_for(&screen, places, painted)?, painted);
    screen.act("mousemove 100 317 click 1 mousemove 400 200 mousedown 1 mousemove 400 260")?;
    screen.act("sleep 0.2 mouseup 1")?;
    let first = [night[0], yellow, yellow, night[3]];
    assert_eq!(wait_for(&screen, places, first)?, first);
    // The first layer is chosen now: Shift pulls it back from a place on the second.
    screen.act("keydown shift mousemove 400 340 mousedown 1 mousemove 400 280")?;
    screen.act("sleep 0.2 mouseup 1 keyup shift")?;
    let second = [yellow, night[1], yellow, night[3]];
    assert_eq!(wait_for(&screen, places, second)?, second);
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// The highest layer that shows at a place is found: not a hidden one, nor one behind its own mask
/// or that of its group, the chosen group for a layer in it, and a lowest layer that fills the
/// picture only when it is chosen.
#[test]
fn a_pull_finds_the_layer_under_the_mouse() -> io::Result<()> {
    let main = r#"from images import Image
from images.editing import Editor
from images.layers import Layer
from images.selections import Selection
from pulling import layer_under


def main() -> Raises[None, ValueError]:
    size = (40, 30)
    box = Image.new("RGBA", (10, 10), "red")
    a = Layer(box.copy(), at=(0, 0), name="a")
    b = Layer(box.copy(), at=(20, 0), name="b")
    group = Layer.group([a, b], name="group")
    photo = Layer(Image.new("RGB", size, "white"), name="photo")
    low = Layer(box.copy(), at=(5, 5), name="low")
    layers = [photo, low, group, Layer(box.copy(), at=(25, 5), name="hidden", visible=False)]
    editor = Editor.from_layers(layers, size)
    names = [layer.name.copy() for layer in editor.layers]
    # On a, low, a over low, b, the hidden layer, the photograph alone, and beside the picture.
    places = [(2.0, 2.0), (12.0, 12.0), (7.0, 7.0), (27.0, 7.0), (33.0, 13.0), (38.0, 28.0)]
    places += [(-3.0, 5.0), (40.0, 5.0)]
    for chosen in ["photo", "group", "b"]:
        editor.choose(names.index(chosen))
        print(chosen, " ".join(names[layer_under(editor, place)].copy() for place in places))
    editor.choose(names.index("a"))
    editor.add_mask(Selection.rectangle(size, (0, 0, 5, 5)))
    editor.choose(names.index("group"))
    editor.add_mask(Selection.rectangle(size, (0, 0, 10, 30)))
    editor.choose(0)
    print("masks", " ".join(names[layer_under(editor, place)].copy() for place in places))
"#;
    let output = run_beside_pulling("photo-under", main)?;
    assert_eq!(
        output,
        "photo a low a b photo photo photo photo\ngroup group low group group group group group \
         group\nb a low a b b b b b\nmasks a low low photo photo photo photo photo\n"
    );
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
    assert_eq!(
        run_beside_pulling("photo-pulling", main)?,
        "(0, 0, 0, 0)\n(0, 0, 0, 0)\nTrue 0 False 4 True\nTrue 0 False 4 True\nFalse 0 False 4 \
         True\n(0, 0, 300, 200)\n"
    );
    Ok(())
}

/// What the program `main` prints, built beside the files of the editor that pull a layer.
fn run_beside_pulling(name: &str, main: &str) -> io::Result<String> {
    let needed = ["pulling.byn", "stand_in.byn"];
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| needed.contains(name)),
        )
        .collect();
    let directory = package(name, &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
