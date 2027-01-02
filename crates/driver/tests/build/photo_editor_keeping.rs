//! The copies of pictures that are not saved, and the list of the files opened last, of the example
//! photo editor (`docs/examples/photo_editor`, roadmap 4.8.298).

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

/// What the program below prints: for each mode, whether the picture, its colours and its lines are
/// as they were, and for each layer its look, how many filters and effects it has, whether it has
/// no adjustment, text and mask, and whether its pixels are the same.
const KEPT: &str = "\
RGBA 1 True
True True True True The Moon [40] [20, 30] M 0,0 L 10,20 True
True True True 0 0 True True True True
True True True 1 0 True True False True
True True True 0 1 True False True True
True True True 0 0 False True False True
RGBA;16 1 True
True True True True The Moon [40] [20, 30] M 0,0 L 10,20 True
True True True 0 0 True True True True
True True True 1 0 True True False True
True True True 0 1 True False True True
True True True 0 0 False True False True
RGBA;F 1 True
True True True True The Moon [40] [20, 30] M 0,0 L 10,20 True
True True True 0 0 True True True True
True True True 1 0 True True False True
True True True 0 1 True False True True
True True True 0 0 False True False True
0 True
new strips 1
True False
the one before True False
and without words True Moon
beside 0
";

/// The program that prints [`KEPT`], and run with an argument, how many copies were left behind.
const COPIES: &str = r##"
import os
import sys
from images import Image
from images.brushes import Brush
from images.editing import Editor, LayerFilter, Text, TextPart
from images.gimp_filters import use_filters
from images.layers import Adjustment, Blend, Effect, Guides
from images.paths import Path as Outline
from images.selections import Selection
from keeping import Copy, Keeper, left_behind, opened_again
from pathlib import Path
from subprocess import run


def whole(copy: InOut[Copy], editor: Editor, started: str) -> Raises[None, OSError | ValueError]:
    """Writes all that is left of `copy`."""
    while copy.is_behind:
        copy.step(editor, "Moon", started)


def edited(mode: str) -> Raises[Editor, OSError | ValueError]:
    """A picture in `mode` with something of every kind."""
    editor = Editor.from_image(Image.new("RGB", (300, 200), "teal"))
    editor.convert(mode)
    editor.begin()
    editor.paint((20.0, 20.0), (200.0, 90.0), Brush(30.0), "#ff8040")
    editor.add_mask(Selection.ellipse((300, 200), (10, 10, 250, 150)))
    use_filters(editor, [LayerFilter("gegl:gaussian-blur", [3.0, 3.0, 0.0, 0.0, 1.0])])
    text = Text("Moon and sea", size=30.0, at=(30, 60), parts=[TextPart(0, 4, color="red")])
    text.path = Outline.from_svg("M 0 60 C 60 0 120 0 180 60")
    editor.add_text(text)
    editor.change_effects([Effect.stroke("navy", 3.0)])
    editor.layers[editor.chosen].mode = Blend.SCREEN
    editor.add_adjustment(Adjustment.invert())
    editor.add_mask(Selection.rectangle((300, 200), (0, 0, 100, 200)))
    editor.put_channel("Left", Selection.rectangle((300, 200), (0, 0, 50, 50)))
    editor.put_guides(Guides([40], [20, 30]))
    editor.put_paths({"Arc": Outline.from_svg("M 0 0 L 10 20")})
    editor.caption.title = "The Moon"
    editor.dpi = (300.0, 300.0)
    editor.choose(1)
    return editor


def same(a: Editor, b: Editor) -> Raises[None, ValueError]:
    """Prints what of `a` is as in `b`."""
    print((a.flat == b.flat).all(), a.mode == b.mode, a.chosen == b.chosen, a.dpi == b.dpi, end=" ")
    print(a.caption.title, a.guides.columns, a.guides.rows, a.paths["Arc"].to_svg(), end=" ")
    print((a.channels["Left"].to_array() == b.channels["Left"].to_array()).all())
    for one, other in zip(a.layers, b.layers):
        print(one.name == other.name, one.mode == other.mode, one.depth == other.depth, end=" ")
        print(len(one.filtered), len(one.effects), one.adjustment is None, end=" ")
        print(one.text is None, one.mask is None, end=" ")
        print((one.image.to_array(f32) == other.image.to_array(f32)).all())


def main() -> Raises[None, OSError | ValueError]:
    if len(sys.argv) > 1:
        print("beside", len(left_behind()))
        return
    copy = Copy.none()
    for mode in ["RGBA", "RGBA;16", "RGBA;F"]:
        editor = edited(mode)
        copy.change()
        whole(copy, editor, "never")
        found = left_behind()
        print(mode, len(found), found[0].line.startswith("Moon   as it was on "))
        again, name = opened_again(found[0].kept, "never")
        same(again, editor)
        undone = again.undo()
        copy.drop()
    print(len(left_behind()), copy.folder == "")

    # A copy begins again after a change, and a damaged one falls back on the one before it.
    editor = edited("RGBA")
    first = editor.flat.copy()
    copy.change()
    whole(copy, editor, "never")
    strips = set([str(each) for each in Path(copy.folder).glob("*.strip")])
    copy.change()
    copy.step(editor, "Moon", "never")
    editor.begin()
    editor.paint((20.0, 120.0), (200.0, 190.0), Brush(30.0), "#ffffff")
    copy.change()
    whole(copy, editor, "never")
    fresh = [str(each) for each in Path(copy.folder).glob("*.strip") if str(each) not in strips]
    print("new strips", len(fresh))
    again, name = opened_again(copy, "never")
    print((again.flat == editor.flat).all(), (first == editor.flat).all())
    Path(fresh[0]).write_text("damaged")
    again, name = opened_again(copy, "never")
    print("the one before", (again.flat == first).all(), Path(fresh[0]).exists())
    (Path(copy.folder) / "copy.json").write_text("")
    again, name = opened_again(copy, "never")
    print("and without words", (again.flat == first).all(), name)
    copy.drop()

    # One that runs is not taken for over when the time zone is another.
    copy.change()
    whole(copy, editor, Keeper.first().started)
    places = {name: os.environ[name] for name in ["PATH", "XDG_STATE_HOME"]}
    places["TZ"] = "Asia/Tokyo"
    beside = run([sys.argv[0].copy(), "beside"], env=places, text=True, capture_output=True)
    print(beside.stdout.strip())
"##;

/// A copy gives back everything of a picture in 8 and 16 bits and in floats, writes again only what
/// changed, and falls back on the one before it when a file of it is damaged.
#[test]
fn a_copy_of_the_example_photo_editor_holds_all_of_a_picture() -> io::Result<()> {
    let mut files = EDITOR.to_vec();
    files.retain(|(name, _)| *name != "main.byn");
    files.push(("main.byn", COPIES));
    let directory = package("photo-copies", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), KEPT);
    Ok(())
}

/// Starts the editor on `screen` with a picture, and gives its window the keyboard.
fn start(screen: &Screen, directory: &Path, program: &Path) -> io::Result<Child> {
    let running = Command::new(program)
        .arg("sea.ppm")
        .current_dir(directory)
        .env("XDG_STATE_HOME", directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    Ok(running)
}

/// How many copies there are, once there are `wanted` or after ten seconds.
fn copies(directory: &Path, wanted: usize) -> io::Result<usize> {
    let folder = directory.join("baryon/photo_editor/unsaved");
    let began = Instant::now();
    loop {
        let mut found = 0;
        if folder.exists() {
            for entry in std::fs::read_dir(&folder)? {
                found += usize::from(entry?.path().join("copy.json").exists());
            }
        }
        if found == wanted || began.elapsed() > Duration::from_secs(10) {
            return Ok(found);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A stroke is there again after the editor was killed. An editor that runs beside does not offer
/// it, saving the picture removes the copy, and the saved file is in the list of recent ones.
#[test]
fn the_example_photo_editor_finds_unsaved_work_again() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-copies", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut sea = b"P6\n900 600\n255\n".to_vec();
    sea.extend([0, 90, 160].repeat(900 * 600));
    std::fs::write(directory.join("sea.ppm"), sea)?;
    let place = [(500, 350)];
    let (blue, yellow) = ([0, 90, 160], [255, 208, 96]);

    let mut running = start(&screen, &directory, &program)?;
    assert_eq!(wait_for(&screen, place, [blue])?, [blue]);
    screen.act("mousemove 400 350 mousedown 1 mousemove 600 350 mouseup 1")?;
    assert_eq!(wait_for(&screen, place, [yellow])?, [yellow]);
    assert_eq!(copies(&directory, 1)?, 1);
    running.kill()?;
    running.wait()?;

    // The question stands where the picture will be.
    running = start(&screen, &directory, &program)?;
    assert_eq!(
        wait_for(&screen, [(60, 94)], [[224, 226, 231]])?,
        [[224, 226, 231]]
    );
    assert_eq!(wait_for(&screen, place, [BACKGROUND])?, [BACKGROUND]);
    screen.act("key Return")?;
    assert_eq!(wait_for(&screen, place, [yellow])?, [yellow]);

    // One that is open now is nothing to ask about.
    let mut beside = start(&screen, &directory, &program)?;
    let shown = wait_for(&screen, place, [blue])?;
    beside.kill()?;
    beside.wait()?;
    assert_eq!(shown, [blue]);

    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    screen.act("key ctrl+s sleep 0.5 key ctrl+a type done.png")?;
    screen.act("key Return sleep 0.5 key Return")?;
    let left = copies(&directory, 0)?;
    running.kill()?;
    running.wait()?;
    assert_eq!(left, 0);
    let recent = std::fs::read_to_string(directory.join("baryon/photo_editor/recent.txt"))?;
    let names: Vec<&str> = recent
        .lines()
        .filter_map(|line| line.rsplit('/').next())
        .collect();
    assert_eq!(names, ["done.png", "sea.ppm"]);
    Ok(())
}
