//! Filters that stay on a layer in the example photo editor (`docs/examples/photo_editor`, roadmap
//! 4.8.10.29): what a layer keeps of each, the panel that opens them again, and strokes below them.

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
['Negative'] 6 Fill True [255   0]
['Negative'] 7 Gradient True
['Negative'] 6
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

/// A stroke goes below the filters of a layer, and the window shows what they make of it while the
/// button is down as when it comes up. Fill does the same, and undo takes each back in one step.
#[test]
fn the_example_photo_editor_paints_below_the_filters() -> io::Result<()> {
    let (directory, program) = build_files("gui-photo-below", EDITOR)?;
    let Some(screen) = Screen::start(&directory)? else {
        return Ok(());
    };
    let mut running = Command::new(program)
        .current_dir(&*directory)
        .env("DISPLAY", &screen.name)
        .spawn()?;
    screen.act("search --sync --onlyvisible --name Baryon windowfocus --sync")?;
    wait_for(&screen, [(2, 2)], [BACKGROUND])?;
    let red = [255, 0, 0];
    for action in [
        "mousemove 400 300 mousedown 1 mousemove 600 300 mouseup 1",
        "mousemove 293 22 click 1 mousemove 293 49 click 1",
        "mousemove 150 258 click 1 key End key Return",
    ] {
        screen.act(action)?;
    }
    let place = [(500, 300)];
    assert_eq!(wait_for(&screen, place, [red])?, [red]);
    let places = [(500, 300), (500, 360)];
    let sky = [17, 27, 72];
    screen.act("mousemove 400 360 mousedown 1 mousemove 600 360")?;
    assert_eq!(wait_for(&screen, places, [red; 2])?, [red; 2]);
    screen.act("mouseup 1")?;
    assert_eq!(wait_for(&screen, places, [red; 2])?, [red; 2]);
    screen.act("key ctrl+z")?;
    let found = wait_for(&screen, [(500, 360), (500, 300)], [sky, red])?;
    assert_eq!(found, [sky, red]);
    running.kill()?;
    running.wait()?;
    Ok(())
}

/// What a layer keeps of every filter makes the same picture again. Filters change places, are
/// hidden and taken away, each time as if they had been used so from the start, and the small
/// stand-in shows them too.
#[test]
fn the_example_photo_editor_uses_kept_filters_again() -> io::Result<()> {
    let main = include_str!("../fixtures/images/editor_staying.byn");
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

/// What the program below prints: each filter with the zoom, whether it was shown to the end of the
/// strokes, by how much that is off from the finished picture, and whether the strokes changed it.
const LIVE: &str = "\
NEGATIVE 1.0 True 0 True
NEGATIVE 0.5 True 1 True
BLUR 1.0 True 1 True
BLUR 0.5 True 4 True
SHARPEN 1.0 True 1 True
REMOVE_SPECKS 1.0 True 0 True
EDGES 1.0 True 0 True
TILES 1.0 waits
RIPPLES 1.0 waits
part True 0 True
shadow True 0 True
mask waits
";

/// The filters above a brush show during its strokes what they make of the picture at the end:
/// exactly on a picture drawn at its own size, one level off for a blur, and close when it is drawn
/// small. Those that need all of the picture, and a stroke on a mask, wait.
#[test]
fn the_example_photo_editor_filters_the_part_around_a_brush() -> io::Result<()> {
    let main = include_str!("../fixtures/images/editor_live.byn");
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| *name != "main.byn"),
        )
        .collect();
    let directory = package("photo-live", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), LIVE);
    Ok(())
}

/// What the program below prints: each filter, whether it may work on a part, whether the layer is
/// then as if it had worked on the whole, whether the stroke changed it, whether undo takes that
/// back, and how many pictures are still held. Last, whether several filters leave what lies far
/// from the stroke alone, and whether a wide blur does.
const AROUND: &str = "\
LEVELS True True True True 0
LEVELS in a corner True True True True 0
LEVELS of 16 bits True True True True 0
CURVES True True True True 0
BRIGHTNESS_AND_CONTRAST True True True True 0
HUE_AND_SATURATION True True True True 0
COLOUR_BALANCE True True True True 0
WHITE_BALANCE True True True True 0
WHITE_BALANCE False True True True 0
WARMTH True True True True 0
NEGATIVE True True True True 0
GREY True True True True 0
OLD_PHOTOGRAPH True True True True 0
STRANGE_COLOURS True True True True 0
SAFE_FOR_TELEVISION True True True True 0
SHADOWS_AND_LIGHTS True True True True 0
CLEAR_OR_SOLID True True True True 0
BLUR True True True True 0
BLUR in a corner True True True True 0
BLUR of 16 bits True True True True 0
BLUR True True True True 0
BLUR in a corner True True True True 0
BLUR of 16 bits True True True True 0
SMOOTH_SURFACES True True True True 0
MOTION_BLUR True True True True 0
LENS_BLUR True True True True 0
LENS_BLUR in a corner True True True True 0
LENS_BLUR of 16 bits True True True True 0
SHARPEN True True True True 0
SHARPEN in a corner True True True True 0
SHARPEN of 16 bits True True True True 0
FINE_DETAIL True True True True 0
REMOVE_SPECKS True True True True 0
RED_EYES True True True True 0
EDGES True True True True 0
REDUCE_NOISE False True True True 0
RIPPLES False True True True 0
several True True True True 0
moved False True True True 0
a wide blur True True True True 0
True False
looked at False True True [True, True, True] True
";

/// After a stroke below filters only the part around it is filtered, and every sample is as if all
/// of the picture had been. Filters for which that does not hold work on all of it.
#[test]
fn the_example_photo_editor_filters_only_around_a_stroke() -> io::Result<()> {
    let main = include_str!("../fixtures/images/editor_around.byn");
    let files: Vec<_> = std::iter::once(("main.byn", main))
        .chain(
            EDITOR
                .iter()
                .copied()
                .filter(|(name, _)| *name != "main.byn"),
        )
        .collect();
    let directory = package("photo-around", &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), AROUND);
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
