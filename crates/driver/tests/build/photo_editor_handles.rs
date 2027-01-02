//! Scaling and turning a layer by handles in the example photo editor
//! (`docs/examples/photo_editor`, roadmap 4.8.84 and 4.8.210): in its window, and with the small
//! stand-in for a large picture.

use super::gui::{BACKGROUND, first_colors, wait_for};
use super::photo_editor::EDITOR;
use super::photo_editor_guides::hide_rulers;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// A corner pulled scales a layer, and a pull beside it with Shift turns it by a quarter. Escape
/// puts it back, Enter keeps it as one step, and the frame is drawn over the picture alone. With
/// Control a corner goes alone.
#[test]
fn the_example_photo_editor_scales_and_turns_a_layer() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-handles", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .env("XDG_STATE_HOME", &*directory)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    hide_rulers(&screen)?;
    // In the box, in it once it is twice as large, and in it once that is turned. The sky has one
    // colour in each row, so it is the same wherever the picture lies.
    let places = [(410, 330), (570, 400), (480, 270)];
    let night = first_colors(&screen, places)?;
    let yellow = [255, 208, 96];
    let blue = [38, 102, 204];
    screen.act("mousemove 60 269 click 1")?;
    assert_eq!(wait_for(&screen, [(240, 269)], [blue])?, [blue]);
    // A yellow box, 100 by 60 pixels of the window, and then nothing selected.
    screen.act(
        "mousemove 400 300 mousedown 1 mousemove 500 360 mouseup 1 \
         mousemove 118 22 click 1 mousemove 118 169 click 1",
    )?;
    let drawn = [yellow, night[1], night[2]];
    assert_eq!(wait_for(&screen, places, drawn)?, drawn);
    screen.act("mousemove 600 440 click 1")?;
    // The picture stays where it is beside the panel, which has nothing where the chosen tool was.
    let tool = [(240, 269)];
    let pulls = "mousemove 500 360 mousedown 1 mousemove 550 390 mousemove 600 420 mouseup 1";
    let turns = "keydown shift mousemove 620 360 mousedown 1 mousemove 580 270 \
                 mousemove 500 240 mouseup 1 keyup shift";
    let turned = [night[0], night[1], yellow];
    for (key, kept) in [("key Escape", drawn), ("key Return", turned)] {
        // Layer, Scale and turn.
        screen.act("mousemove 204 22 click 1 mousemove 204 265 click 1")?;
        assert_eq!(wait_for(&screen, tool, [BACKGROUND])?, [BACKGROUND]);
        let edge: [_; 7] = std::array::from_fn(|row| (430, 297 + row));
        assert!(
            screen.colors(edge)?.iter().any(|color| color[2] > 150),
            "the frame's upper side"
        );
        for (action, expected) in [(pulls, [yellow, yellow, night[2]]), (turns, turned)] {
            screen.act(action)?;
            let found = wait_for(&screen, places, expected)?;
            assert_eq!(found, expected, "after {action}");
        }
        screen.act(key)?;
        assert_eq!(wait_for(&screen, tool, [blue])?, [blue]);
        assert_eq!(wait_for(&screen, places, kept)?, kept, "after {key}");
    }
    screen.act("key ctrl+z")?;
    assert_eq!(wait_for(&screen, places, drawn)?, drawn, "taken back");
    // A corner pulled with Control goes alone: right of the box, below its old middle, is yellow
    // now, and beside its upper right corner there is as much sky as before.
    let beside = [(530, 375), (510, 303), (418, 312)]; // between the lines in the frame
    let sky = screen.colors(beside)?;
    let pulled = [yellow, sky[1], yellow];
    screen.act(
        "mousemove 204 22 click 1 mousemove 204 265 click 1 mousemove 500 360 keydown ctrl \
         mousedown 1 mousemove 550 390 mousemove 600 420 mouseup 1 keyup ctrl",
    )?;
    assert_eq!(wait_for(&screen, beside, pulled)?, pulled, "one corner");
    screen.act("key Return")?;
    assert_eq!(wait_for(&screen, tool, [blue])?, [blue]);
    assert_eq!(wait_for(&screen, beside, pulled)?, pulled, "kept");
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// Moves, bends and masks a layer in the whole picture and in its small stand-in, without a window.
const SMALL: &str = r##"
import gui
from handles import Handles, Pose
from images import Image
from images.editing import Editor
from images.selections import Selection


def center(pixels: Array[u8, 3]) -> tuple[f64, f64]:
    """The mean column and row of what is redder than the ground."""
    total, across, along = 0.0, 0.0, 0.0
    for row in range(pixels.shape[0]):
        for column in range(pixels.shape[1]):
            more = float(pixels[row, column, 0]) - 32.0
            total += more
            across += more * float(column)
            along += more * float(row)
    return (across / total, along / total)


def is_alike(
    editor: Editor, handles: InOut[Handles], near: f64
) -> Raises[bool, RuntimeError | ValueError]:
    """Whether the stand-in looks like the whole picture drawn as small, and what is on the layer
    lies in the same place, as `near` as that in pixels."""
    layers = [layer.copy() for layer in editor.layers]
    whole = Editor.from_layers(layers, editor.size)
    whole.select(editor.selection())
    view = gui.view()
    view.zoom = 1.0
    view.x = 900.0
    view.y = 700.0
    view.place = gui.Box(340.0, 8.0, 400.0, 250.0)
    stand = handles.small(whole, view)
    handles.follow(stand)
    handles.change(whole)
    small = Image.fromarray(whole.flat).reduce(stand.step).to_array(u8)
    most = 0
    for row in range(small.shape[0]):
        for column in range(small.shape[1]):
            for channel in range(3):
                shown = int(stand.editor.flat[row, column, channel])
                most = max(most, abs(int(small[row, column, channel]) - shown))
    x0, y0 = center(small)
    x1, y1 = center(stand.editor.flat)
    print("step", stand.step, len(stand.view.lines))
    # The faintest edges, with an alpha of a few in 255, are rounded at other sizes.
    return most <= 8 and abs(x1 - x0) < near and abs(y1 - y0) < near


def apart(old: tuple[f64, f64, f64, f64], new: tuple[f64, f64, f64, f64]) -> f64:
    """How far the ends of two lines are apart at most."""
    first = max(abs(new[0] - old[0]), abs(new[1] - old[1]))
    return max(first, abs(new[2] - old[2]), abs(new[3] - old[3]))


def main() -> Raises[None, RuntimeError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (2400, 1600), "#203040"))
    soft = Selection.ellipse(editor.size, (600, 400, 1400, 1000)).feather(40.0)
    editor.select(soft)
    editor.fill("#e0a040")
    editor.select(None)
    match Handles.around(editor):
        case Handles() as found:
            handles = found.copy()
            handles.pose = Pose(150.0, -80.0, 20.0, 30.0, 90.0, -40.0)
            print("alike", is_alike(editor, handles, 0.05))
            # One corner alone, by where it lies in the picture: the others stay.
            before = handles.lines()
            print("pulled", handles.pull_corner(1, (1700.0, 500.0)))
            after = handles.lines()
            print("stays", apart(before[2], after[2]) < 1e-6, apart(before[3], after[3]) < 1e-6)
            x, y, _, _ = after[1]
            print("goes", round(x, 6), round(y, 6))
            print("dented", handles.pull_corner(1, (1000.0, 750.0)))
            # Rounded faint edges no longer even out: one side of the ellipse is larger now.
            print("bent", is_alike(editor, handles, 0.1))
            editor.select(Selection.ellipse(editor.size, (300, 300, 1000, 900)).feather(40.0))
            print("selected", is_alike(editor, handles, 0.1))
            editor.add_mask()
            editor.select(None)
            # The faint half of a soft mask on a soft edge rounds otherwise, unpulled too.
            print("masked", is_alike(editor, handles, 0.25))
        case None:
            print("nothing")
    editor.choose(0)
    editor.fill("#00000000")
    print("empty", Handles.around(editor) is None)
"##;

/// In the small stand-in for a large picture a layer goes where it goes in the whole one, masked or
/// not, and so does what is selected of it. Numbers and handles agree about where that is.
#[test]
fn the_example_photo_editor_s_handles_are_alike_on_the_small_picture() -> io::Result<()> {
    // The handles use the filters of the layer again, so they need nearly all of the example.
    let mut files = EDITOR.to_vec();
    files.retain(|(name, _)| *name != "main.byn");
    files.push(("main.byn", SMALL));
    let directory = package("photo-small-handles", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let step = "step 2 36";
    let bent = "step 2 40"; // and four lines inside the frame
    assert_eq!(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .collect::<Vec<_>>(),
        [
            step,
            "alike True",
            "pulled True",
            "stays True True",
            "goes 1700.0 500.0",
            "dented False",
            bent,
            "bent True",
            bent,
            "selected True",
            bent,
            "masked True",
            "empty True"
        ]
    );
    Ok(())
}
