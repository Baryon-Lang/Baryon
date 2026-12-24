//! Text with an arrow or a box (roadmap 3.15.17, decision 0046), built and run: `ax.annotate` and
//! the `bbox=` of `ax.text` draw as matplotlib 3.11's do.
//!
//! The reference file in `tests/fixtures/plotting` was written by this program and checked
//! against matplotlib's drawing of the same figure; its `README.md` says how.

use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name`, runs it there, and returns what it printed and the
/// file `plot.svg` it wrote, empty when it wrote none.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<(Output, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    let plot = fs::read_to_string(directory.join("plot.svg")).unwrap_or_default();
    Ok((ran, plot))
}

/// Twelve plots drawn as the stored reference file: open, filled, double, bar, solid and simple
/// arrows, straight and bent, from a place in data and from an offset, square and rounded boxes,
/// and texts of several lines.
#[test]
fn annotations_are_drawn_as_the_reference_file() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/annotations.byn");
    let (ran, plot) = run("plot-annotations", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let stored =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting/annotations.svg");
    let expected = fs::read_to_string(stored)?;
    assert!(plot == expected, "the plot is not the reference file");
    Ok(())
}

/// An annotation whose point is outside the axes is left out with its text, unless
/// `annotation_clip` is `False` or the point is not in data coordinates; so is one whose point is
/// `NaN`. Neither changes the range shown.
#[test]
fn an_annotation_of_a_point_outside_is_left_out() -> io::Result<()> {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([0, 10], [0, 5])
    arrow = plt.FancyArrowPatch("->")
    ax.annotate("outside", (30, 2), (6, 4), arrowprops=arrow)
    ax.annotate("forced", (30, 2), (6, 4), annotation_clip=False)
    ax.annotate("missing", (float("nan"), 2.0), (6, 4))
    ax.annotate("fraction", (1.1, 1.1), xycoords="axes fraction")
    ax.savefig("plot.svg")
"#;
    let (ran, plot) = run("plot-annotations-clip", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = ["outside", "forced", "missing", "fraction", ">10<", ">12<"]
        .map(|text| plot.contains(text));
    assert_eq!(drawn, [false, true, false, true, true, false]);
    Ok(())
}

/// Arrows over distances so great that halving them meets the limit of an `f64` before the
/// tolerance are drawn, and the program ends: the search for where a path leaves a text once ran
/// for ever there.
#[test]
fn arrows_over_huge_distances_end() -> io::Result<()> {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.set_xlim(0, 10)
    ax.set_ylim(0, 10)
    near = plt.FancyArrowPatch("->")
    ax.annotate("a", (1, 1), (1e14, 4), arrowprops=plt.FancyArrowPatch(shrink=0.05))
    ax.annotate("b", (1, 1), (2, 4), arrowprops=near, fontsize=1e300)
    bent = plt.FancyArrowPatch("->", connectionstyle="arc3,rad=1e300")
    ax.annotate("c", (1, 1), (2, 4), arrowprops=bent)
    ax.annotate("d", (1, 1), (2, 4), arrowprops=plt.FancyArrowPatch("->", relpos=(1e200, -1e200)))
    ax.savefig("plot.svg")
"#;
    let (ran, plot) = run("plot-annotations-far", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert!(plot.ends_with("</svg>\n"), "the plot is not whole");
    Ok(())
}

/// An empty text draws no box, but its arrow still starts at the edge of the one it would have, as
/// tall as a line: matplotlib 3.11 starts these 156.6 and 164.2 points down the page.
#[test]
fn an_empty_text_has_no_box() -> io::Result<()> {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.set_xlim(0, 10)
    ax.set_ylim(0, 10)
    box = plt.FancyBboxPatch(boxstyle="square,pad=1", facecolor="olive")
    arrow = plt.FancyArrowPatch("-", shrinkA=0, shrinkB=0, color="red")
    ax.annotate("", (5, 9), (5, 5), arrowprops=arrow, bbox=box)
    ax.annotate("", (5, 9), (5, 5), arrowprops=arrow, bbox=box, va="top")
    ax.savefig("plot.svg")
"#;
    let (ran, plot) = run("plot-annotations-empty", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert!(!plot.contains("#808000"), "an empty text has a box");
    for start in ["L236.160 156.569L", "L236.160 164.167L"] {
        assert!(plot.contains(start), "no arrow starts at {start}");
    }
    Ok(())
}

/// A style or a place matplotlib has and `byplot` lacks, or that neither has, panics with those
/// that work.
#[test]
fn unknown_styles_and_places_panic() -> io::Result<()> {
    let cases = [
        (
            "arrow",
            "arrowprops=plt.FancyArrowPatch(\"fancy\")",
            "'fancy' is not an arrow style",
        ),
        (
            "setting",
            "arrowprops=plt.FancyArrowPatch(\"->,size=2\")",
            "size",
        ),
        (
            "bend",
            "arrowprops=plt.FancyArrowPatch(\"->\", \"angle3\")",
            "'angle3' is not a connection style: use 'arc3' or 'arc3,rad=0.2'",
        ),
        (
            "box",
            "bbox=plt.FancyBboxPatch(\"larrow\")",
            "'larrow' is not a box style: use 'square' or 'round'",
        ),
        (
            "color",
            "bbox=plt.FancyBboxPatch(facecolor=\"scarlet\")",
            "'scarlet' is not a color",
        ),
        (
            "place",
            "xycoords=\"figure fraction\"",
            "'figure fraction' is not a valid coordinate",
        ),
    ];
    for (name, argument, message) in cases {
        let program = format!(
            "import byplot as plt\n\n\ndef main():\n    \
             plt.axes().annotate(\"a\", (1, 2), (3, 4), {argument})\n"
        );
        let (ran, _plot) = run(&format!("plot-annotations-{name}"), &program)?;
        assert_eq!(ran.status.code(), Some(101));
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
