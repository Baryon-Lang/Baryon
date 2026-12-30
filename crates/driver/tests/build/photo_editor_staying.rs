//! Filters that stay on a layer in the example photo editor (`docs/examples/photo_editor`, roadmap
//! 4.8.10.29): what a layer keeps of each, and the panel that opens them again.

use super::gui::{BACKGROUND, wait_for};
use super::photo_editor::EDITOR;
use super::window::{Screen, build_files};
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Takes the slider Black of Levels to its start.
const BLACK: &str = "mousemove 150 258 click 1 key Home";

/// Presses Take away, below the settings of Levels.
const AWAY: &str = "mousemove 200 438 click 1";

/// The paper of the chart that Levels shows.
const CHART: [[u8; 3]; 1] = [[250, 250, 250]];

/// What the program below prints: the filters of the layer after each deed, how many steps there
/// are, and whether the layer is what they make.
const STAYING: &str = "\
wrong: 0
['Negative', 'Tiles', 'Ripples'] 3 True
['Negative', 'Tiles', 'Ripples'] 4 True
['Ripples', 'Negative', 'Tiles'] 4 True
[] 4 True
['Negative', 'Tiles', 'Ripples'] True
[] 4 True
[] 4
the layer has no filters to merge
[]
4 [191 127  63] [191 127  63] False
";

/// A filter that was kept can be changed after another step, and Escape leaves it as it was. Taken
/// away, it leaves the pixels before it, and undo brings it back.
#[test]
fn the_example_photo_editor_changes_a_filter_later() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-staying", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let place = [(500, 300)];
    let (yellow, red) = ([255, 208, 96], [255, 0, 0]);
    let filters = "mousemove 206 22 click 1 mousemove 206 457 click 1";
    let steps = [
        (
            "mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1",
            yellow,
        ),
        // Levels with Black at its end.
        ("mousemove 293 22 click 1 mousemove 293 49 click 1", yellow),
        ("mousemove 150 258 click 1 key End", red),
        ("key Return", red),
        // Again, with Black at its start.
        (filters, red),
        (BLACK, yellow),
        ("key Escape", red),
        (filters, red),
        (BLACK, yellow),
        ("key Return", yellow),
        ("key ctrl+z", red),
        (filters, red),
        (AWAY, yellow),
        ("key Return", yellow),
        ("key ctrl+z", red),
        ("key ctrl+z", yellow),
    ];
    for (action, expected) in steps {
        screen.act(action)?;
        let found = wait_for(&screen, place, [expected])?;
        assert_eq!(found, [expected], "after {action}");
        if action == filters {
            // The picture looks the same with the panel, so wait for the panel's chart itself.
            assert_eq!(wait_for(&screen, [(60, 126)], CHART)?, CHART);
        }
    }
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// What a layer keeps of every filter makes the same picture again. Filters change places, are
/// hidden and taken away, each time as if they had been used so from the start, and the small
/// stand-in shows them too.
#[test]
fn the_example_photo_editor_uses_kept_filters_again() -> io::Result<()> {
    let main = r##"
import gui
from filters import Filter
from images import Image
from images.editing import Editor, LayerFilter
from images.selections import Selection
from staying import Staying, merge, used
from trial import Trial


def same(image: Image, other: Image) -> bool:
    """Whether two images hold the same samples."""
    return image.size == other.size and bool((image.to_array(u8) == other.to_array(u8)).all())


def keep(editor: InOut[Editor], filter: Filter) -> Raises[None, RuntimeError | ValueError]:
    """Tries `filter` on the chosen layer and keeps it."""
    trial = Trial.begin(filter, editor.pixels())
    trial.start(editor)
    trial.change(editor)


def is_right(editor: Editor) -> Raises[bool, RuntimeError | ValueError]:
    """Whether the chosen layer shows what its filters make."""
    filters = editor.filters()
    return same(used(editor.unfiltered(), filters, 0, len(filters), 1.0), editor.pixels())


def named(editor: Editor) -> list[str]:
    """The names of the chosen layer's filters."""
    return [each.name.copy() for each in editor.filters()]


def main() -> Raises[None, RuntimeError | ValueError]:
    layer = Image.new("RGBA", (40, 30), "orange")
    layer.line([(0, 0), (39, 22)], "navy", width=3)
    wrong = 0
    for number in range(56):
        trial = Trial.begin(Filter(number), layer)
        for k in range(len(trial.values)):
            trial.values[k] *= 0.9
        trial.points[-1].insert(1, (0.25, 0.75))
        wrong += 0 if same(Trial.again(trial.kept(), layer).made(), trial.made()) else 1
    print("wrong:", wrong)

    editor = Editor.from_image(layer)
    editor.choose(0)
    for filter in [Filter.NEGATIVE, Filter.TILES, Filter.RIPPLES]:
        keep(editor, filter)
    print(named(editor), len(editor.steps()), is_right(editor))
    staying = Staying.begin(editor)
    staying.filters[1].visible = False
    staying._turn_to(0)
    staying.change(editor)
    print(named(editor), len(editor.steps()), is_right(editor))
    moved = staying.filters.pop(2)
    staying.filters.insert(0, moved)
    staying._turn_to(0)
    staying.change(editor)
    print(named(editor), len(editor.steps()), is_right(editor))
    while len(staying.filters) > 0:
        staying.filters.pop()
    staying.change(editor)
    staying.change(editor)
    print(named(editor), len(editor.steps()), same(editor.pixels(), layer))
    editor.undo()
    print(named(editor), is_right(editor))

    # Not to be changed later: one step all the same.
    trial = Trial.begin(Filter.TILES, editor.pixels())
    trial.start(editor)
    trial.stays = False
    trial.change(editor)
    print(named(editor), len(editor.steps()), same(editor.pixels(), trial.made()))
    editor.undo()
    merge(editor)
    print(named(editor), len(editor.steps()))
    try:
        merge(editor)
    except ValueError as error:
        print(error)
    editor.select(Selection.rectangle(editor.size, (0, 0, 10, 10)))
    keep(editor, Filter.NEGATIVE)
    print(named(editor))

    # A large picture drawn small.
    large = Editor.from_image(Image.new("RGB", (1600, 1200), "#4080c0"))
    large.choose(0)
    keep(large, Filter.NEGATIVE)
    keep(large, Filter.TILES)
    again = Staying.begin(large)
    view = gui.view()
    view.zoom = 0.25
    view.place = gui.Box(0.0, 0.0, 400.0, 300.0)
    small = again.small(large, view)
    again.follow(small)
    print(small.step, small.editor.flat[100, 100, :], large.flat[400, 400, :], again.waits())
"##;
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| *name != "main.byn"),
        )
        .collect();
    let directory = package("photo-staying", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), STAYING);
    Ok(())
}
