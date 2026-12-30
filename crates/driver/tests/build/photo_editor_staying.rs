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
['Negative']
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

/// What the program below prints: how many numbers each filter has and how many of them the panel
/// shows, whether a layer looks the same with its filters used again, and with one of this
/// program's on top of GIMP's.
const OF_GIMP: &str = "\
Gaussian blur 5 5 True
Levels 28 25 True
Hue saturation 22 28 True
Colorize 7 3 True
Curves 6 0 True
Over the edge True 1
['gegl:box-blur', 'gimp:desaturate', 'gimp:posterize', 'Negative'] True
True
changed: True
taken away: 3 True
It takes a picture of 4800 by 4800, more than 22369621 pixels. [3.0] True
True [[], [3.0]]
";

/// The panel shows the filters that GIMP kept on a layer of a file, small pictures and large ones.
#[test]
fn the_example_photo_editor_changes_the_filters_of_gimp() -> io::Result<()> {
    let main = r##"
from filters import Filter
from gimps import made_as_gimp, label_of, parts_of, rows_of
from images import Image
from images.editing import Editor, LayerFilter
from images.gimp_filters import settings_of, with_filters
from pictures import opened
from staying import Staying
from trial import Trial


def same(image: Image, other: Image) -> bool:
    """Whether two images hold the same samples."""
    return image.size == other.size and bool((image.to_array(u8) == other.to_array(u8)).all())


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    # A plain picture stays plain when it is blurred, small as well.
    paper = Image.new("RGBA", (40, 40), "#4080c0")
    for name in [
        "gegl:gaussian-blur", "gimp:levels", "gimp:hue-saturation", "gimp:colorize", "gimp:curves",
    ]:
        numbers: list[f64] = []
        for _, usual in settings_of(name):
            numbers.extend(usual)
        shown = 0
        for part in range(max(len(parts_of(name)), 1)):
            shown += len(rows_of(name, part))
        filter = LayerFilter(name.copy(), numbers.copy())
        small = made_as_gimp(filter, paper, 4.0)
        print(
            label_of(filter), len(numbers), shown, same(small, with_filters(paper, [filter.copy()]))
        )

    editor = opened("filters-stack.xcf")
    was = editor.pixels()
    staying = Staying.begin(editor)
    staying.change(editor)
    print(editor.layers[editor.chosen].name, same(was, editor.pixels()), len(editor.steps()))
    trial = Trial.begin(Filter.NEGATIVE, editor.pixels())
    trial.start(editor)
    trial.change(editor)
    negative = editor.pixels()
    again = Staying.begin(editor)
    again.change(editor)
    print([each.name.copy() for each in editor.filters()], same(negative, editor.pixels()))
    editor.undo()
    editor.undo()
    editor.undo()
    print(same(was, editor.pixels()))

    other = Staying.begin(editor)
    other.filters[2].settings[0] = 2.0  # Posterize with two levels
    other._turn_to(2)
    other.change(editor)
    print("changed:", not same(was, editor.pixels()))
    other.filters.pop()
    other.filters.pop()
    other.filters.pop()
    other.change(editor)
    print("taken away:", 3 - len(editor.filters()), same(editor.unfiltered(), editor.pixels()))

    # A blur that the small picture of the panel can take, and this one cannot.
    large = Editor.from_image(Image.new("RGBA", (100, 100), "navy"))
    large.change_filters(
        [LayerFilter("gegl:invert-gamma"), LayerFilter("gegl:box-blur", [3.0])],
        Image.new("RGBA", (100, 100), "yellow"),
    )
    blurred = Staying.begin(large)
    blurred.change(large)
    was = large.pixels()
    blurred.filters[1].settings[0] = 2350.0
    with_filters(Image.new("RGBA", (4, 4), "gray"), [blurred.filters[1].copy()])
    blurred.change(large)
    print(blurred.said, blurred.filters[1].settings, same(was, large.pixels()))
    blurred.change(large)
    print(blurred.said == "", [each.settings.copy() for each in large.filters()])
"##;
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| *name != "main.byn"),
        )
        .collect();
    let directory = package("photo-gimps", &files)?;
    let stack = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gimp_xcf/filters-stack.xcf"
    );
    std::fs::copy(stack, directory.join("filters-stack.xcf"))?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).current_dir(&*directory).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), OF_GIMP);
    Ok(())
}
