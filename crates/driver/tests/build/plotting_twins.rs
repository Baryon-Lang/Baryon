//! A second x or y axis (roadmap 4.2.19.27, decision 0046), built and run: axes attached with
//! `ax.twiny(top)` and `ax.twinx(right)` are drawn as matplotlib 3.11 draws those it makes with
//! `top = ax.twiny()` and `right = ax.twinx()`.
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

/// Six plots with a second axis, laid out by `tight_layout`, drawn as the stored reference file:
/// a top axis with a label, a legend and a grid of its own; a right axis with an offset text and
/// a wider x range, which both show; a top and a right axis on one plot, under a title of two
/// lines; a logarithmic top axis; fixed ticks and a y range fixed through the attached axes; and a
/// line over bars. The cycle of colors starts again in the attached axes.
#[test]
fn second_axes_are_drawn_as_the_reference_file() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/twins.byn");
    let (ran, plot) = run("plot-twins", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting/twins.svg");
    let expected = fs::read_to_string(stored)?;
    assert!(plot == expected, "the plot is not the reference file");
    Ok(())
}

/// What is set on either axes last holds for the axis they share: a range, a scale or names set on
/// the attached axes before they are attached, and a range set on the first ones afterwards.
#[test]
fn a_shared_axis_takes_what_was_set_last() -> io::Result<()> {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.bar(["a", "b"], Array([1.0, 2.0]))
    ax.set_xlim(-3.0, 3.0)
    right = plt.axes()
    right.plot(["a", "b"], Array([10.0, 1000.0]))
    right.set_yscale("log")
    right.set_xlim(-7.0, 9.0)
    ax.twinx(right)
    print(ax.xlim, ax.ylog, ax.twins[0].ylog, ax.categories)
    ax.set_xlim(-1.0, 2.0)
    top = plt.axes()
    top.set_yscale("log")
    top.set_yticks(Array([1.0, 2.0]))
    ax.twiny(top)
    print(ax.xlim, ax.ylog, ax.yticks is None, len(ax.twins))
    ax.savefig("plot.svg")
"#;
    let (ran, plot) = run("plot-twins-shared", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "(-7.0, 9.0) False True ['a', 'b']\n(-1.0, 2.0) True False 2\n"
    );
    assert_eq!(plot.matches(">a</text>").count(), 1);
    Ok(())
}

/// Axes that cannot be attached stop the program: ones that hold a second axis or a colorbar
/// themselves, and ones that name other categories along the x axis they would share.
#[test]
fn axes_that_cannot_be_attached_panic() -> io::Result<()> {
    let cases = [
        (
            "nested",
            "    top.twinx(plt.axes())\n    ax.twiny(top)\n",
            "attach every axes to the first one, not to a second",
        ),
        (
            "colorbar",
            "    top.imshow(Array.zeros((2, 2)))\n    top.colorbar()\n    ax.twiny(top)\n",
            "a second axes has no colorbar; put it on the first",
        ),
        (
            "names",
            "    ax.bar([\"a\"], Array([1.0]))\n    top.bar([\"b\"], Array([1.0]))\n    ax.twinx(top)\n",
            "twinx needs the same names along x on both axes, in the same order",
        ),
    ];
    for (name, body, message) in cases {
        let program = format!(
            "import byplot as plt\n\n\ndef main():\n    ax = plt.axes()\n    top = plt.axes()\n{body}"
        );
        let (ran, _plot) = run(&format!("plot-twins-{name}"), &program)?;
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
