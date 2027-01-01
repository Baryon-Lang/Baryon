//! Level bars, bars on top of others and stems (roadmap 3.15.28 and 3.15.29, decision 0046), built
//! and run: `barh`, `bar` with `bottom` and `stem` draw as matplotlib 3.11's do.
//!
//! The reference file in `tests/fixtures/plotting` was written by this program and checked
//! against matplotlib's drawing of the same figures; its `README.md` says how.

use super::plotting_pdf::well_formed;
use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name` and runs it there; returns what it printed and the
/// folder it ran in.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    Ok((ran, directory))
}

/// Six plots drawn as the stored reference file, and as a PDF page a reader can open.
#[test]
fn bars_and_stems_are_drawn_as_the_reference_file() {
    let program = include_str!("../fixtures/plotting/bars.byn");
    let (ran, directory) = run("plotting-bars", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting/bars.svg");
    let drawn = fs::read_to_string(directory.join("plot.svg")).unwrap();
    assert!(
        drawn == fs::read_to_string(stored).unwrap(),
        "the plot is not the reference file"
    );
    let page = fs::read(directory.join("plot.pdf")).unwrap();
    assert!(well_formed(&page).is_some(), "plot.pdf is not a PDF file");
}

/// Every form of a call draws what the form with arrays draws, a base of zeros draws plain `bar`,
/// `scatter` takes names as they do, and a bar with a NaN or infinite side draws nothing and leaves the range shown alone.
#[test]
fn each_form_draws_the_same_bars() {
    let program = r#"
import byplot as plt
from math import inf, nan


def drawn(ax: plt.Axes) -> Raises[str, OSError | ValueError]:
    """The SVG file of `ax`."""
    ax.savefig("a.svg")
    with open("a.svg") as file:
        return file.read()


def main() -> Raises[None, OSError | ValueError]:
    names = ["a", "b"]
    sizes = Array([1.0, 3.0])
    base = Array([2.0, 1.0])
    ax = plt.axes()
    ax.barh(names, sizes, left=base)
    first = drawn(ax)
    ax = plt.axes()
    ax.barh(names, [1.0, 3.0], left=[2.0, 1.0])
    print(drawn(ax) == first)
    ax = plt.axes()
    ax.barh(Array(names), sizes, left=base)
    print(drawn(ax) == first)
    ax = plt.axes()
    ax.barh(names, Array([1, 3]), left=base)
    print(drawn(ax) == first)
    ax = plt.axes()
    ax.barh([0.0, 1.0], [1.0, 3.0], left=[2.0, 1.0])
    ax.set_yticks([0.0, 1.0], names)
    print(drawn(ax) == first)
    ax = plt.axes()
    ax.bar(names, sizes, bottom=base)
    second = drawn(ax)
    ax = plt.axes()
    ax.bar(names, [1.0, 3.0], bottom=[2.0, 1.0])
    print(drawn(ax) == second)
    ax = plt.axes()
    ax.bar([0.0, 1.0], [1.0, 3.0], bottom=[2.0, 1.0])
    ax.set_xticks([0.0, 1.0], names)
    print(drawn(ax) == second)
    ax = plt.axes()
    ax.bar(names, sizes, bottom=Array.zeros(2))
    third = drawn(ax)
    ax = plt.axes()
    ax.bar(names, sizes)
    print(drawn(ax) == third)
    ax = plt.axes()
    ax.barh([0.0, 1.0, 2.0, 3.0], [1.0, 3.0, nan, inf])
    fourth = drawn(ax)
    ax = plt.axes()
    ax.barh([0.0, 1.0], [1.0, 3.0])
    print(drawn(ax).count("<rect"), fourth.count("<rect"))
    ax = plt.axes()
    ax.stem([0.0, 1.0], [1.0, 3.0])
    fifth = drawn(ax)
    ax = plt.axes()
    ax.stem(sizes)
    print(drawn(ax) == fifth)
    ax = plt.axes()
    ax.scatter(names, sizes)
    sixth = drawn(ax)
    ax = plt.axes()
    ax.scatter([0.0, 1.0], [1.0, 3.0])
    ax.set_xticks([0.0, 1.0], names)
    print(drawn(ax) == sixth)
"#;
    let (ran, _directory) = run("plotting-bars-forms", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "True\nTrue\nTrue\nTrue\nTrue\nTrue\nTrue\n5 5\nTrue\nTrue\n"
    );
}

/// What matplotlib raises an error for panics with what is wrong.
#[test]
fn bars_that_do_not_match_panic() {
    let cases = [
        (
            "widths",
            "ax.barh([1.0, 2.0], [1.0])",
            "barh needs as many widths and lefts as bars: 2, not 1 and 2",
        ),
        (
            "bottoms",
            "ax.bar([1.0, 2.0], [1.0, 2.0], bottom=[1.0])",
            "bar needs as many heights and bottoms as bars: 2, not 2 and 1",
        ),
        (
            "opacity",
            "ax.barh([1.0], [1.0], alpha=2.0)",
            "alpha (2.0) is outside 0-1 range",
        ),
        (
            "stems",
            "ax.stem([1.0, 2.0], [1.0])",
            "stem needs x and y of the same length: x has 2 and y has 1",
        ),
        (
            "places",
            "ax.bar([1.0], [1.0], align=\"left\")",
            "'left' is not a valid value for align: use 'center' or 'edge'",
        ),
        (
            "errors",
            "ax.bar([1.0, 2.0], [1.0, 2.0], yerr=[0.1])",
            "errorbar needs",
        ),
        (
            "blending",
            "ax.imshow(Array([[1.0]]), interpolation=\"bicubic\")",
            "interpolation='bicubic' is not built: use 'auto', 'antialiased', 'nearest', 'none' or \
             'bilinear'",
        ),
        (
            "channels",
            "ax.imshow(Array([[[1.0, 2.0]]]))",
            "Invalid shape (1, 1, 2) for image data",
        ),
        (
            "nothing",
            "ax.stem(Array.zeros(0))",
            "stem needs at least one point",
        ),
    ];
    for (name, call, message) in cases {
        let program =
            format!("import byplot as plt\n\n\ndef main():\n    ax = plt.axes()\n    {call}\n");
        let (ran, _directory) = run(&format!("plotting-bars-{name}"), &program).unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
}

/// Each program of the page builds, runs and writes its picture.
#[test]
fn the_examples_of_the_page_run() {
    let page = include_str!("../../../../docs/reference/plot-bars.md");
    let pictures = [
        "moons.svg",
        "power.svg",
        "nights.svg",
        "sales.svg",
        "fruits.svg",
        "bands.svg",
        "spectrum.svg",
        "weights.svg",
    ];
    let programs: Vec<&str> = page
        .split("```python\n")
        .skip(1)
        .filter_map(|rest| rest.split("```").next())
        .collect();
    assert_eq!(programs.len(), pictures.len());
    for (program, picture) in programs.iter().zip(pictures) {
        let (ran, directory) = run(&format!("plotting-page-{picture}"), program).unwrap();
        assert_eq!(stderr(&ran), "", "{picture}");
        assert!(directory.join(picture).exists(), "{picture}");
    }
}
