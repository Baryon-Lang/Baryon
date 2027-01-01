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

/// Errors that differ below and above a bar, errors of level bars, whiskers at percentiles, the
/// outline of a level histogram and the sizes of ticks are those matplotlib 3.11.2 draws (roadmap
/// 3.15.42).
#[test]
fn errors_whiskers_and_ticks_have_matplotlibs_sizes() {
    let program = r#"import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    y = Array([3.0, 5.0, -2.0])
    low = Array([0.5, 1.0, 0.25])
    high = Array([1.0, 0.5, 0.75])
    ax = plt.axes()
    ax.bar(Array([0.0, 1.0, 2.0]), y, yerr=[low, high], capsize=4)
    print(ax.artists[1].y[:8])
    named = plt.axes()
    named.bar(["a", "b", "c"], y, yerr=Array([[0.5, 1.0, 0.25], [1.0, 0.5, 0.75]]), capsize=4)
    print(named.artists[1].y[:8])
    level = plt.axes()
    level.barh(["a", "b", "c"], [3.0, 5.0, -2.0], xerr=[0.5, 1.0, 0.25])
    print(level.artists[1].x[:8], level.artists[1].y[:2])
    values = Array.arange(0.0, 101.0) ** 2.0
    for ends in [(5.0, 95.0), (0.0, 100.0)]:
        boxes = plt.axes()
        boxes.boxplot(values, whis=ends)
        print(boxes.artists[1].y, boxes.artists[3].y)
    ax = plt.axes()
    ax.hist(values, bins=4, histtype="step", orientation="horizontal")
    ax.tick_params(length=8, width=2, pad=6)
    ax.tick_params(axis="y", length=0)
    ax.savefig("level.svg")
"#;
    let (ran, directory) = run("plotting-bar-sizes", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[ 2.5   4.     nan  4.    5.5    nan -2.25 -1.25]\n\
         [ 2.5   4.     nan  4.    5.5    nan -2.25 -1.25]\n\
         [ 2.5   3.5    nan  4.    6.     nan -2.25 -1.75] [0. 0.]\n\
         [625.  25.] [5625. 9025.]\n[625.   0.] [ 5625. 10000.]\n"
    );
    let svg = fs::read_to_string(directory.join("level.svg")).unwrap();
    // The outline of 50, 21, 16 and 14 elements from the left edge out and back.
    assert!(svg.contains(
        "M57.600 295.488L397.714 295.488L397.714 235.008L200.448 235.008L200.448 174.528\
         L166.437 174.528L166.437 114.048L152.832 114.048L152.832 53.568L57.600 53.568"
    ));
    // A tick 8 points long and 2 wide under 10, its number 6 points lower, and none beside y.
    assert!(svg.contains(
        "M125.623 307.584L125.623 315.584\" fill=\"none\" stroke=\"#000000\" stroke-width=\"2.0\""
    ));
    assert!(svg.contains("<text x=\"125.623\" y=\"329.182\""));
    assert_eq!(svg.matches("stroke-width=\"2.0\"").count(), 6);
    assert!(!svg.contains("L54.100 "));
}

/// The bars of `grouped_bar` stand where matplotlib 3.11.2 puts them, `label_outer` leaves the
/// labels of the outer axes alone, and what cannot be grouped is named (roadmap 3.15.44).
#[test]
fn groups_of_bars_stand_as_matplotlibs() {
    let program = r#"import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    fig = plt.subplots(2, 2)
    drawn = fig.axes[0].grouped_bar(
        {"2024": [1.0, 2.5, 3.0], "2025": [1.5, 2.0, 3.5], "2026": [2.0, 2.2, 4.0]},
        tick_labels=["A", "B", "C"],
    )
    for bars in drawn.bar_containers:
        print(bars._middle + 1.0, bars.datavalues)
    table = Array([[1.0, 2.0], [3.0, 1.0], [2.0, 2.0]])
    lying = fig.axes[1].grouped_bar(
        table, labels=["x", "y"], positions=Array([0.0, 2.0, 4.0]), group_spacing=1.0,
        bar_spacing=0.5, orientation="horizontal", colors=["C3", "k"],
    )
    for bars in lying.bar_containers:
        print(bars._middle, bars.datavalues, bars.orientation)
    counts = fig.axes[2].grouped_bar([[1, 2], [3, 4]], labels=["p", "q"])
    print(counts.bar_containers[1]._middle)
    arrays = fig.axes[3].grouped_bar({"one": Array([1.0, 2.0])})
    print(arrays.bar_containers[0]._middle + 1.0)
    for k in range(4):
        fig.axes[k].set_xlabel(f"x{k}")
        fig.axes[k].set_ylabel(f"y{k}")
        fig.axes[k].label_outer(remove_inner_ticks=k == 1)
        print(fig.axes[k].xlabel, fig.axes[k].ylabel)
    fig.savefig("groups.svg")
"#;
    let (ran, directory) = run("plotting-groups", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[0.77777778 1.77777778 2.77777778] [1.  2.5 3. ]\n\
         [1. 2. 3.] [1.5 2.  3.5]\n\
         [1.22222222 2.22222222 3.22222222] [2.  2.2 4. ]\n\
         [-0.42857143  1.57142857  3.57142857] [1. 3. 2.] horizontal\n\
         [0.42857143 2.42857143 4.42857143] [2. 1. 2.] horizontal\n\
         [0.14285714 1.14285714]\n[1. 2.]\n y0\n \nx2 y2\nx3 \n"
    );
    let svg = fs::read_to_string(directory.join("groups.svg")).unwrap();
    // The upper row keeps its bars but loses the names of its groups, and the lower right axes
    // loses its numbers along y.
    for (name, shown) in [
        ("A", false),
        ("x0", false),
        ("y0", true),
        ("x3", true),
        ("y3", false),
    ] {
        assert_eq!(svg.contains(&format!(">{name}</text>")), shown, "{name}");
    }
    let cases = [
        (
            "[[1.0], [1.0, 2.0]]",
            "dataset 0 has 1 elements but dataset 1 has 2 elements.",
        ),
        (
            "[[1.0], [2.0]], labels=[\"a\"]",
            "needs one label for each of the 2 sets, not 1",
        ),
        (
            "[[1.0, 2.0, 3.0]], positions=Array([0.0, 1.0, 3.0])",
            "must be equidistant",
        ),
        (
            "[[1.0]], orientation=\"up\"",
            "'up' is not a valid value for orientation",
        ),
    ];
    for (k, (call, message)) in cases.iter().enumerate() {
        let program =
            format!("import byplot as plt\n\n\ndef main():\n    plt.axes().grouped_bar({call})\n");
        let (ran, _directory) = run(&format!("plotting-groups-{k}"), &program).unwrap();
        assert_eq!(ran.status.code(), Some(101), "{call}");
        assert!(stderr(&ran).contains(message), "{call}: {}", stderr(&ran));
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
        "surveys.svg",
        "sales.svg",
        "fruits.svg",
        "bands.svg",
        "elements.svg",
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
