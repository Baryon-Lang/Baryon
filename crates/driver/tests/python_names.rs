//! The notes under errors about names a Python programmer expects: modules, built-ins and
//! module functions that Baryon has under another name or does another way (roadmap 1.7.89).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. The
/// program's first newline is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The first lines of a data program say where each module's work is done here. A `from` line
/// that asks a missing module for two names is one error, not two.
#[test]
fn a_python_module_says_what_to_use_instead() {
    let program = r"
import pandas as pd
from numpy import array, linspace
from astropy.table import Table
";
    let expected = r#"
error: no module named `pandas`
 --> main.byn:1:18
  |
1 | import pandas as pd
  |                  ^^ no such module
  = note: `DataFrame` is built in, with no import: `DataFrame.read_csv(path)` for `pd.read_csv(path)` (guide, "A worked analysis with DataFrame")

error: no module named `numpy`
 --> main.byn:2:6
  |
2 | from numpy import array, linspace
  |      ^^^^^ no such module
  = note: arrays are built in, with no import: `Array([1.0, 2.0])` for `np.array([1.0, 2.0])`, and `sin` and the like come from `math` (guide, "Coming from NumPy")

error: no module named `astropy.table`
 --> main.byn:3:6
  |
3 | from astropy.table import Table
  |      ^^^^^^^^^^^^^ no such module
  = note: the module is `astrobaryon.table` here"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// A Python built-in Baryon does without says what does its job.
#[test]
fn a_python_built_in_says_what_to_write() {
    let program = r"
def main():
    try:
        print(1)
    except FileNotFoundError:
        print(format(2))
";
    let expected = r#"
error: undefined name `FileNotFoundError`
 --> main.byn:4:12
  |
4 |     except FileNotFoundError:
  |            ^^^^^^^^^^^^^^^^^ not defined in this scope
  = note: catch `OSError` and look at its kind: `except OSError as error:`, then `if error.kind == ErrorKind.FILE_NOT_FOUND:`, after `from os import ErrorKind`

error: undefined name `format`
 --> main.byn:5:15
  |
5 |         print(format(2))
  |               ^^^^^^ not defined in this scope
  = note: write it in an f-string: `f"{value:.2f}"`"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// `str.format` and `frozenset` say what to write instead.
#[test]
fn text_formatting_and_frozen_sets_say_what_to_write() {
    let program = r#"
def main():
    print("{} is {:.2f}".format("argon", 39.948))
    print(frozenset([1]))
"#;
    let expected = r#"
error: undefined name `frozenset`
 --> main.byn:3:11
  |
3 |     print(frozenset([1]))
  |           ^^^^^^^^^ not defined in this scope
  = note: use a `set`: a function that takes one cannot change it, unless its parameter is `InOut[set[T]]`

error: `str` has no method `format`
 --> main.byn:2:11
  |
2 |     print("{} is {:.2f}".format("argon", 39.948))
  |           ^^^^^^^^^^^^^^^^^^^^^ not defined on `str`
  = note: write the values inside an f-string: `f"{name} is {mass:.2f}"` for `"{} is {:.2f}".format(name, mass)`"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// `random.random()` and pyplot's functions on the current axes say how the same is written.
#[test]
fn a_module_function_done_another_way_says_which() {
    let program = r#"
import byplot as plt
import random


def main():
    print(random.random())
    plt.xlabel("time")
"#;
    let expected = r#"
error: `random.random` is not in Baryon yet
 --> main.byn:6:11
  |
6 |     print(random.random())
  |           ^^^^^^^^^^^^^^^ not built
  = note: every random number comes from a generator you make with its seed: `rng = random.Random(42)`, then `rng.random(...)` gives Python's numbers for that seed

error: `byplot.xlabel` is not in Baryon yet
 --> main.byn:7:5
  |
7 |     plt.xlabel("time")
  |     ^^^^^^^^^^^^^^^^^^ not built
  = note: write it on the axes: `ax = plt.axes()`, then `ax.set_xlabel(...)`"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// The programs the notes describe pass the check, so the advice can be followed.
#[test]
fn the_advice_passes_the_check() {
    let program = r#"
import byplot as plt
from os import ErrorKind
from random import default_rng


def main() -> Raises[None, OSError | ValueError]:
    rng = default_rng(42)
    ax = plt.axes()
    ax.plot(Array([1.0, 2.0]), rng.random(2))
    ax.set_xlabel("time")
    try:
        with open("notes.txt") as file:
            print(file.read())
    except OSError as error:
        if error.kind == ErrorKind.FILE_NOT_FOUND:
            print("missing")
    ax.savefig("plot.png")
"#;
    assert_eq!(check_one(program), "");
}

/// `skimage` says which module has its functions (roadmap 4.8.44).
#[test]
fn skimage_says_where_its_functions_are() {
    let program = r"
from skimage.filters import threshold_otsu
";
    let expected = r"
error: no module named `skimage.filters`
 --> main.byn:1:6
  |
1 | from skimage.filters import threshold_otsu
  |      ^^^^^^^^^^^^^^^ no such module
  = note: scikit-image's functions are in one module here, under their own names: `from images.analysis import label, threshold_otsu`";
    assert_eq!(check_one(program), expected.trim_start());
}

/// A name of Pillow's that `images` does another way says which (roadmap 4.8.40).
#[test]
fn a_name_of_pillow_says_what_images_has() {
    let program = r"
from PIL import Image
";
    let expected = r"
error: no module named `PIL`
 --> main.byn:1:6
  |
1 | from PIL import Image
  |      ^^^ no such module
  = note: the module is `images` here, with Pillow's names: `from images import Image, ImageOps`";
    assert_eq!(check_one(program), expected.trim_start());

    let program = r#"
from images import Image, ImageDraw


def main() -> Raises[None, ValueError]:
    image = Image.new("RGB", (9, 9))
    image.transpose(Image.Transpose.ROTATE_90)
    draw = ImageDraw.Draw(image)
    image.show()
"#;
    let expected = r#"
error: `images.ImageDraw` is not in Baryon yet
 --> main.byn:1:27
  |
1 | from images import Image, ImageDraw
  |                           ^^^^^^^^^ not defined there
  = note: shapes are drawn on the picture itself: `image.line((0, 0, 99, 99), fill="red")`, and so with `rectangle`, `ellipse`, `arc`, `chord`, `pieslice`, `polygon` and `text`

error: `Image` has no field or method `Transpose`
 --> main.byn:6:21
  |
6 |     image.transpose(Image.Transpose.ROTATE_90)
  |                     ^^^^^^^^^^^^^^^ not defined on this class
  = note: import it beside `Image`: `from images import Image, Transpose`, then `Transpose.FLIP_LEFT_RIGHT`

error: `Image` has no field or method `show`
 --> main.byn:8:5
  |
8 |     image.show()
  |     ^^^^^^^^^^ not defined on this struct
  = note: save it and open the file in a viewer: `image.save("look.png")`"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// A parameter that a method of Pillow's `Image` has and Baryon's has not says what to write.
#[test]
fn a_parameter_of_pillow_says_what_to_write() {
    let program = r#"
from images import Image


def main() -> Raises[None, OSError | ValueError]:
    image = Image.new("RGB", (9, 9))
    image.save("a.jpg", optimize=True, quality=80)
    image.save("a.gif", save_all=True)
"#;
    let expected = r#"
error: `save` has no parameter `optimize`
 --> main.byn:6:25
  |
6 |     image.save("a.jpg", optimize=True, quality=80)
  |                         ^^^^^^^^ unknown parameter
  = note: leave it out: the picture is the same without it. `quality` sets the size of a JPEG file, and `compress_level` that of a PNG or TIFF file

error: `save` has no parameter `save_all`
 --> main.byn:7:25
  |
7 |     image.save("a.gif", save_all=True)
  |                         ^^^^^^^^ unknown parameter
  = note: `Image.save_all(path, frames, duration=100, loop=0)` writes a list of pictures as an animation"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// Python's last lines are accepted in the one shape that does what a program does anyway, and
/// only at the end of the file (roadmap 1.7.121.5).
#[test]
fn a_file_may_end_by_calling_main() {
    let main = "def main():\n    print(1)\n\n\n";
    for last in [
        "if __name__ == \"__main__\":\n    main()\n",
        "if __name__ == '__main__': main()  # start\n",
    ] {
        assert_eq!(check_one(&format!("{main}{last}")), "", "{last}");
    }
    for other in [
        "if __name__ == \"__main__\":\n    print(2)\n",
        "if __name__ == \"__main__\":\n    main()\n    main()\n",
        "if __name__ == \"__main__\":\n    main()\nelse:\n    main()\n",
        "if __name__ == \"__main__\":\n    main(1)\n",
        "if __name__ != \"__main__\":\n    main()\n",
        "if __name__ == \"main\":\n    main()\n",
        "if __name__ == \"__main__\":\n    main()\n\n\nLIMIT: Final = 1\n",
    ] {
        let report = check_one(&format!("{main}{other}"));
        assert!(
            report.contains("only definitions may be at the top level of a module"),
            "{other}: {report}"
        );
    }
    let program = r#"
import sys


def main() -> int:
    return 1


if __name__ == "__main__":
    sys.exit(main())
"#;
    let expected = r#"
error: only definitions may be at the top level of a module
 --> main.byn:8:1
  |
8 | if __name__ == "__main__":
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^ this is code that would run when the module loads
  = note: a module holds only imports, `Final` constants, type aliases, functions and classes; the program starts at its `main` function
  = note: move this into `main` or another function

error: undefined name `__name__`
 --> main.byn:8:4
  |
8 | if __name__ == "__main__":
  |    ^^^^^^^^ not defined in this scope
  = note: a program always starts at `main`, so nothing needs to ask: `if __name__ == "__main__": main()` is accepted as a file's last lines, in only that shape. Put other code in `main`, which ends with `sys.exit(status)` to give a status"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// A name that only lacks its import gets the line to add, and each of those lines is one that the
/// compiler takes. `datetime.now()` is of the class, `@dataclass` has one error and not two.
#[test]
fn a_name_without_its_import_gets_the_line_to_write() {
    let names = "\
Counter, defaultdict, deque, Path, timedelta, reduce, accumulate, combinations, islice, pairwise, \
permutations, zip_longest, BytesIO, StringIO, ErrorKind, default_rng, perf_counter, sleep, \
bisect_left, bisect_right, heapify, heappop, heappush, dedent, stdev, quad, simpson, solve_ivp, \
trapezoid, curve_fit, minimize, CubicSpline, EarthLocation, SkyCoord, Table, Time, \
datetime.now(), glob(\"*\"), bisect([1])";
    let found = check_one(&format!(
        "@deprecated(\"use g\")\ndef f() -> None:\n    pass\n\n\ndef main():\n    print({names})\n"
    ));
    let imports: Vec<&str> = found
        .lines()
        .filter_map(|line| line.split_once("import it first, `")?.1.strip_suffix('`'))
        .collect();
    assert_eq!(imports.len(), 1 + names.split(", ").count(), "{found}");
    assert!(imports.contains(&"from datetime import datetime"));
    assert!(imports.contains(&"from warnings import deprecated"));
    let program = format!("{}\n\n\ndef main():\n    print(1)\n", imports.join("\n"));
    assert_eq!(check_one(&program), "");

    let program = r"
@dataclass
class Star(Struct):
    mass: f64


def main():
    print(Star(1.0))
";
    let expected = r"
error: `@dataclass` is not needed
 --> main.byn:1:1
  |
1 | @dataclass
  | ^^^^^^^^^^
  = note: a class with the base `Struct` is one already: `class Star(Struct):`";
    assert_eq!(check_one(program), expected.trim_start());
}

/// The notes of `program`'s errors, one a line, each after the first line of its error.
fn notes(program: &str) -> String {
    check_one(program)
        .lines()
        .filter_map(|line| match line.trim_start().strip_prefix("= note") {
            Some(note) => Some(format!("  = note{note}")),
            None => line.starts_with("error").then(|| line.to_owned()),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Calls of the linear algebra and of the arrays that `NumPy` takes: each has one error, which
/// says how the same is written, and none is about the inside of the library.
#[test]
fn an_array_of_the_wrong_kind_says_what_to_write() {
    let program = r"
import linalg
from linalg import LinAlgError


def main() -> Raises[None, LinAlgError]:
    whole = Array([[2, 0], [0, 3]])
    print(linalg.eigh(whole))
    waves = Array([[1j, 0j], [0j, 2j]])
    print(linalg.eigvals(waves))
    print(linalg.pinv(waves))
    print(Array.moveaxis(whole, 0, 1))
    Array.set_printoptions(precision=3)
    tall = Array([[1.0, 2.0], [3.0, 4.0]])
    print(tall.dot(Array([1.0, 1.0])))
";
    let expected = r#"
error: `linalg.eigh` needs `T` to be a `Float`, found `i64`
  = note: convert it: `whole.astype(f64)`
error: no overload of `linalg.eigvals` takes these arguments
  = note: `a` takes `Array[f64, 2]` or `Array[f32, 2]`, found `Array[complex128, 2]`; it takes real numbers only: `waves.real` is the real part of each, without the imaginary one
error: `a` has type `Array[f64, 2]`, found `Array[complex128, 2]`
  = note: it takes real numbers only: `waves.real` is the real part of each, without the imaginary one
error: `Array` has no function `moveaxis`
  = note: write the axes in their new order, `c.transpose(0, 2, 1)`, or `a.T` for a matrix
error: `Array` has no function `set_printoptions`
  = note: say how to write each number where it is written: `f"{x:.3f}"`, or `[f"{x:.3f}" for x in a]` for an array
error: `dot` needs a vector, found `Array[f64, 2]`
  = note: for a matrix product, use `@`"#;
    assert_eq!(notes(program), expected.trim_start());
}

/// Random numbers, plots and lists: the parameters have the names the documentation gives them.
#[test]
fn a_call_as_in_numpy_or_matplotlib_says_what_to_write() {
    let program = r#"
import byplot as plt
from itertools import chain
from random import default_rng


def main() -> Raises[None, OSError | ValueError]:
    rng = default_rng(1)
    print(rng.normal(0.0, "wide", 3))
    print(rng.normal(mean=0.0))
    ax = plt.axes()
    ax.errorbar(Array([1, 2]), Array([3, 4]), yerr=Array([1, 1]))
    plt.show()
    parts = [[1, 2], [3]]
    print(list(chain.from_iterable(parts)))
    xs = [1]
    xs.extend((2, 3))
    xs += (4,)
"#;
    let expected = r"
error: no overload of `normal` takes these arguments
  = note: `scale` takes `f64`, found `str`
error: no overload of `normal` takes these arguments
  = note: there is no parameter `mean`; the parameters are `loc`, `scale`, `size`
error: no overload of `errorbar` takes these arguments
  = note: `x` takes `Array[f64, 1]` or `Array[datetime, 1]` or `list[D]`, found `Array[i64, 1]`; convert it: `Array([1, 2]).astype(f64)`
error: `plt.show` is missing the argument `figs`
  = note: no figure is the current one, so say which: `ax.show()`
error: `chain` is a function, not a type
  = note: join the lists in a comprehension: `[x for part in parts for x in part]`
error: expected `list[i64]`, found `tuple[i64, i64]`
  = note: write a list: `[2, 3]`
error: expected `list[i64]`, found `tuple[i64]`
  = note: write a list: `[4]`";
    assert_eq!(notes(program), expected.trim_start());
}
