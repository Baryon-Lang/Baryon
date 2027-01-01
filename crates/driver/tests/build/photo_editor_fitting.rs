//! Filters that stay on the layers of the example photo editor (`docs/examples/photo_editor`) while
//! the picture is scaled and turned, and on a selected part of a layer (roadmap 4.8.202), and while
//! the picture is cut and the layer is pulled (roadmap 4.8.281).

use super::photo_editor::EDITOR;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// What the program below prints: the filters that look otherwise with fitted settings than when a
/// large picture is drawn small, because they hold a length that is no setting, and then after each
/// deed the filters of the layer, whether it is what they make, and how many steps there are.
const FITTED: &str = "\
another length: ['WOVEN_RIBBONS', 'TORN_EDGE', 'OLD_PRINT']
a part: ['Blur [6.0]', 'Negative []'] (4, 0, 24, 30) True 2 steps
outside as before: True
scaled: ['Blur [3.0]', 'Negative []'] (1, 0, 13, 15) True 3 steps
undone: ['Blur [6.0]', 'Negative []'] (4, 0, 24, 30) True 3 steps
turned: ['Blur [6.0]', 'Negative []'] (0, 16, 30, 36) True 3 steps
a panel: ['Blur [6.0]', 'Negative []'] (4, 0, 24, 30) True 3 steps
too large: ['Blur [6.0]'] False 2 steps
";

/// What the second program prints: whether a filter was used again when the pull was over, and the
/// same of the layer then and once the picture is cut.
const PULLED: &str = "\
used again: True
pulled: ['Blur [6.0]'] True 2 steps
cut: ['Blur [6.0]'] True 3 steps
";

/// What both programs begin with: ways to keep a filter as a person does, and to tell what a layer
/// has.
const HELPERS: &str = r#"
from arranging import reshape
from filters import Filter
from fitting import scaled, use_after_move, use_again
from images import Image, Transpose
from images.editing import Editor
from images.selections import Selection
from making import made_by
from pulling import Pulling
from staying import Staying, used
from trial import Trial


def same(image: Image, other: Image) -> bool:
    """Whether two images hold the same samples."""
    return image.size == other.size and bool((image.to_array(u8) == other.to_array(u8)).all())


def keep(
    editor: InOut[Editor], filter: Filter, first: f64 | None = None
) -> Raises[None, RuntimeError | ValueError]:
    """Tries `filter` on the chosen layer, with its `first` setting, and keeps it."""
    trial = Trial.begin(filter, editor.pixels())
    trial.start(editor)
    if first is not None:
        trial.values[0] = first
    trial.change(editor)


def tell(what: str, editor: Editor) -> Raises[None, RuntimeError | ValueError]:
    """The filters of the chosen layer."""
    filters = editor.filters()
    box = ""
    match filters[-1].mask:
        case Selection() as mask:
            box = f" {mask.bounds()}"
        case None:
            pass
    names = [f"{each.name} {each.settings}" for each in filters]
    right = same(used(editor.unfiltered(), filters, 0, len(filters), 1.0), editor.pixels())
    print(f"{what}: {names}{box} {right} {len(editor.steps())} steps")
"#;

/// What `main`, a program's `main` after `HELPERS`, prints when it is built beside the files of the
/// example.
fn printed(name: &str, main: &str) -> io::Result<String> {
    let whole = format!("{HELPERS}\n\n{main}");
    let mut files = EDITOR.to_vec();
    files.retain(|(name, _)| *name != "main.byn");
    files.push(("main.byn", &whole));
    let directory = package(name, &files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let output = Command::new(program).output()?;
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// A filter on a selected part of a layer stays with that part. All filters are used again when the
/// picture is scaled or turned, and blurs as wide as the new picture asks.
#[test]
fn the_example_photo_editor_fits_filters_to_another_size() -> io::Result<()> {
    let main = r#"
def main() -> Raises[None, RuntimeError | ValueError]:
    layer = Image.new("RGBA", (40, 30), "orange")
    layer.line([(0, 0), (39, 22)], "navy", width=3)
    wrong: list[str] = []
    for number in range(61):
        filter = Filter(number)
        trial = Trial.begin(filter, layer)
        small = Trial.again(scaled(trial.kept(), 0.5), layer)
        if not same(made_by(filter, layer, trial.values, trial.points, 2.0), small.made()):
            wrong.append(filter.name.copy())
    print("another length:", wrong)

    editor = Editor.from_image(layer)
    editor.choose(0)
    editor.select(Selection.rectangle(editor.size, (4, 0, 24, 30)))
    keep(editor, Filter.BLUR, 6.0)
    keep(editor, Filter.NEGATIVE)
    tell("a part", editor)
    beside = (24, 0, 40, 30)
    print("outside as before:", same(editor.pixels().crop(beside), layer.crop(beside)))
    editor.resize((20, 15), keep_filters=True)
    use_again(editor, 0, 1, 0.5)
    tell("scaled", editor)
    editor.undo()
    tell("undone", editor)
    editor.transpose(Transpose.ROTATE_90, keep_filters=True)
    use_again(editor, 0, 1, 1.0)
    tell("turned", editor)
    editor.undo()
    staying = Staying.begin(editor)
    staying.change(editor)
    tell("a panel", editor)

    # More than a filter takes: the scaled pixels stay as they are.
    far = Editor.from_image(layer)
    far.choose(0)
    keep(far, Filter.BLUR, 6.0)
    far.resize((41, 31), keep_filters=True)
    use_again(far, 0, 1, 1e12)
    tell("too large", far)
"#;
    assert_eq!(printed("photo-fitting", main)?, FITTED);
    Ok(())
}

/// Filters are used again when a pull is over and when the picture is cut, each time as a part of
/// that step.
#[test]
fn the_example_photo_editor_uses_filters_again_after_a_pull() -> io::Result<()> {
    let main = r#"
def main() -> Raises[None, RuntimeError | ValueError]:
    layer = Image.new("RGBA", (40, 30), "orange")
    layer.line([(0, 0), (39, 22)], "navy", width=3)
    # Pulled in two movements until the button comes up, and cut to what is selected.
    pulled = Editor.from_image(layer)
    pulled.choose(0)
    keep(pulled, Filter.BLUR, 6.0)
    pulling = Pulling.first()
    for way in [(-9, 0), (-14, 4)]:
        pulling.move(pulled, way)
    print("used again:", use_after_move(pulled))
    tell("pulled", pulled)
    pulled.select(Selection.rectangle(pulled.size, (5, 5, 30, 25)))
    reshape(pulled, 0)
    tell("cut", pulled)
"#;
    assert_eq!(printed("photo-fitting-pulled", main)?, PULLED);
    Ok(())
}
