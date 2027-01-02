//! Areas on their side and on one another, steps, and lines without ends (roadmap 3.15.76,
//! decision 0046), built and run: each lies where matplotlib 3.11.2 puts it.

use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::{Command, Output};

/// Builds `program` as the package `name`, runs it there, and returns what it printed with the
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

/// The ranges round every kind of area and line, and the sides of what is drawn, are matplotlib's.
#[test]
fn areas_and_lines_lie_as_in_matplotlib() -> io::Result<()> {
    let (ran, _) = run("plot-areas", include_str!("../fixtures/plotting/areas.byn"))?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/plotting/matplotlib_areas.txt")
    );
    Ok(())
}

/// What the picture of the shapes is made of: outlines of steps, and areas along dates.
const SHAPES: &str = r#"
from datetime import date, datetime
from math import nan

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    steps = plt.axes()
    steps.stairs(Array([1.0, nan, 2.0]))
    steps.stairs([1.0], [0.0, 2.0], baseline=None, orientation="horizontal")
    for one in steps.artists:
        if len(one.x) > 1:
            print(one.x, one.y)
    days = [date(2026, 1, 1), date(2026, 1, 2), date(2026, 1, 3)]
    moments = Array([datetime(2026, 1, 1), datetime(2026, 1, 2), datetime(2026, 1, 3)])
    y = Array([1.0, 2.0, 1.5])
    when = plt.axes()
    when.fill_between(days, y, where=y > 1.2)
    when.fill_between(days, y)
    when.fill_between(moments, y, 2.0 * y)
    when.stackplot(moments, [y.copy(), y.copy()], labels=["a"])
    for one in when.artists:
        if len(one.x) > 1:
            print(repr(one.label), one.color, one.y)
    line = plt.axes()
    line.axline((0.0, 1.0), (1.0, 2.0))
    line.set_xlim(-2, 2)
    line.set_ylim(0, 3)
    line.savefig("line.svg")
"#;

/// `stairs` goes down to its baseline at both ends and beside a missing value, or nowhere without
/// one; areas follow dates, with and without `where`; and `axline` is cut where matplotlib cuts
/// it, at the edges of the axes.
#[test]
fn steps_and_dated_areas_have_their_outlines() -> io::Result<()> {
    let (ran, directory) = run("plot-area-shapes", SHAPES)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
[ 0.  0.  1.  1. nan  2.  2.  3.  3. nan] [ 0.  1.  1.  0. nan  0.  2.  2.  0. nan]
[ 1.  1.  1.  1. nan] [ 0.  0.  2.  2. nan]
'' #1f77b4 [nan 2.  1.5 0.  0.  nan]
'' #ff7f0e [1.  2.  1.5 0.  0.  0.  nan]
'' #2ca02c [1.  2.  1.5 3.  4.  2.  nan]
'a' #1f77b4 [0.  0.  0.  1.5 2.  1.  nan]
'' #ff7f0e [1.  2.  1.5 3.  4.  2.  nan]
"
    );
    let drawn = fs::read_to_string(directory.join("line.svg"))?;
    assert!(
        drawn.contains("M146.880 307.584L414.720 41.472\""),
        "{drawn}"
    );
    Ok(())
}

/// What a filled polygon draws: its inside in the next color of the bars' cycle, and an edge where
/// matplotlib 3.11.2 draws one.
const CORNERS: &str = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array([0.0, 1.0, 0.5])
    y = Array([0.0, 0.0, 1.0])
    ax = plt.axes()
    ax.fill(x, y, label="first")
    ax.bar([2.0], [1.0])
    ax.fill(x, y)
    ax.fill(x, y, "r")
    ax.fill([0, 1, 1], [0, 0, 1], color="g", alpha=0.5, linewidth=2.0, label="both")
    ax.fill(x, y, facecolor="none", edgecolor="k", label="edge")
    ax.fill(x, y, facecolor="y")
    ax.fill(x, y)
    for one in ax.artists:
        print(repr(one.label), one.color, one.linewidth, one.alpha, one.x)
    ax.savefig("corners.svg")
"#;

/// `fill` paints what matplotlib's does, in the same colors: a color by position is that of the
/// inside alone, `color=` is the edge's too, and each call without one takes the next of the cycle
/// that `bar` takes from.
#[test]
fn polygons_are_filled_from_their_corners() -> io::Result<()> {
    let (ran, directory) = run("plot-fill-corners", CORNERS)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
'first' #1f77b4 0.0 1.0 [0.  1.  0.5 0. ]
'' #ff7f0e 0.0 1.0 [1.6]
'' #2ca02c 0.0 1.0 [0.  1.  0.5 0. ]
'' #ff0000 0.0 1.0 [0.  1.  0.5 0. ]
'both' #008000 0.0 0.5 [0. 1. 1. 0.]
'' #008000 2.0 0.5 [0. 1. 1. 0.]
'' #000000 1.0 1.0 [0.  1.  0.5 0. ]
'' #bfbf00 0.0 1.0 [0.  1.  0.5 0. ]
'' #8c564b 0.0 1.0 [0.  1.  0.5 0. ]
"
    );
    let drawn = fs::read_to_string(directory.join("corners.svg"))?;
    assert!(drawn.contains("stroke-opacity=\"0.5\""), "{drawn}");
    Ok(())
}

/// A legend at `"best"` passes over the gap of a line with a NaN point, and stands at the free
/// lower right where matplotlib puts it. 1.0.0 took the gap for a crossing of every place, so it
/// put the legend at the upper right, over the line.
#[test]
fn a_gap_in_a_line_does_not_cross_the_legend() -> io::Result<()> {
    let program = r#"
from math import nan

import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([-1.0, 5.0, nan, -1.0, 1.5], [2.8, 2.8, nan, 0.2, 0.2], label="two parts")
    ax.set_xlim(0, 4)
    ax.set_ylim(0, 3)
    ax.legend()
    ax.savefig("gap.svg")
"#;
    let (ran, directory) = run("plot-gap-legend", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("gap.svg"))?;
    let label = drawn.lines().find(|line| line.contains(">two parts<"));
    assert!(
        label.is_some_and(|line| line.contains(" y=\"296.182\"")),
        "{label:?}"
    );
    Ok(())
}

/// What matplotlib raises for panics with words of the same meaning, at the call.
#[test]
fn areas_refuse_what_matplotlib_refuses() -> io::Result<()> {
    let cases = [
        ("ax.axline((0.0, 0.0))", "axline needs 'xy2' or 'slope'"),
        (
            "ax.axline((0.0, 0.0), (1.0, 1.0), slope=1.0)",
            "axline takes 'xy2' or 'slope', not both",
        ),
        (
            "ax.axline((1.0, 2.0), (1.0, 2.0))",
            "cannot draw a line through two identical points ((1.0, 2.0))",
        ),
        (
            "ax.loglog(x, x); ax.axline((1.0, 2.0), slope=2.0)",
            "'slope' cannot be used with non-linear scales",
        ),
        (
            "ax.stairs([1.0, 2.0], [0.0, 1.0])",
            "stairs needs one edge more than values: 3, not 2",
        ),
        (
            "ax.stackplot(x, [x.copy(), Array.zeros(2)])",
            "stackplot needs curves of 3 elements, not 2",
        ),
        (
            "ax.stackplot(x, [x.copy()], baseline=\"middle\")",
            "'middle' is not a baseline: use 'zero', 'sym', 'wiggle' or \
             'weighted_wiggle'",
        ),
        (
            "ax.fill(x, Array.zeros(2))",
            "fill needs x and y of the same length, not 3 and 2",
        ),
        (
            "ax.fill(x, x, alpha=2.0)",
            "alpha (2.0) is outside 0-1 range",
        ),
        (
            "ax.fill_betweenx(x, x, 0.0, where=Array.fill(2, True))",
            "fill_betweenx needs a where for each of 3 points, not 2",
        ),
    ];
    let mut program = String::from(
        "import sys\n\nimport byplot as plt\n\n\n\
         def main() -> Raises[None, ValueError]:\n    ax = plt.axes()\n    \
         x = Array([0.0, 1.0, 2.0])\n    case = int(sys.argv[1])\n",
    );
    for (number, (call, _)) in cases.iter().enumerate() {
        program += "    if case == ";
        program += &number.to_string();
        program += ":\n        ";
        program += call;
        program += "\n";
    }
    let directory = package("plot-area-panics", &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (number, (call, report)) in cases.iter().enumerate() {
        let ran = Command::new(&executable).arg(number.to_string()).output()?;
        assert_eq!(ran.status.code(), Some(101), "{call}");
        let report = format!("panic: assertion failed: {report}");
        let given = panic_report(&ran);
        assert!(given.starts_with(&report), "{call}: {given}");
    }
    Ok(())
}

/// Distributions, bars narrower than their bins and areas under steps, beside a NaN and with
/// `where`, as the reference file has them, which was laid beside matplotlib's.
#[test]
fn steps_of_data_are_drawn_as_the_reference_file() -> io::Result<()> {
    let (ran, directory) = run(
        "plot-data-steps",
        include_str!("../fixtures/plotting/data_steps.byn"),
    )?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("data_steps.svg"))?;
    let expected = include_str!("../fixtures/plotting/data_steps.svg");
    assert_eq!(
        drawn, expected,
        "data_steps.svg differs from the reference file"
    );
    Ok(())
}

/// Equal elements make one step, a list and whole numbers draw the same line, and dates take
/// `step` too.
#[test]
fn equal_elements_make_one_step() -> io::Result<()> {
    let program = r#"
from datetime import date

import byplot as plt


def main() -> Raises[None, ValueError]:
    ax = plt.axes()
    ax.ecdf([2.0, 1.0, 2.0, 5.0])
    ax.ecdf(Array([2, 1, 2, 5]), complementary=True)
    ax.fill_between([date(1970, 1, 1), date(1970, 1, 3)], Array([1.0, 2.0]), step="mid")
    for one in ax.artists:
        if len(one.x) > 1:
            print(one.x, one.y)
"#;
    let (ran, _directory) = run("plot-equal-steps", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(
        printed,
        "[1. 1. 2. 5.] [0.   0.25 0.75 1.  ]\n\
         [1. 2. 5. 5.] [1.   0.75 0.25 0.  ]\n\
         [ 0.  1.  1.  2.  2.  1.  1.  0. nan] [ 1.  1.  2.  2.  0.  0.  0.  0. nan]\n"
    );
    Ok(())
}

/// What is no distribution and no kind of step is refused with what is wrong.
#[test]
fn data_without_steps_panics() -> io::Result<()> {
    let cases = [
        ("ecdf(Array.zeros(0))", "ecdf needs at least one element"),
        ("ecdf([1.0, nan])", "ecdf() does not support NaNs"),
        (
            "ecdf([1.0, 2.0], [1.0])",
            "ecdf needs a weight for each of 2 elements, not 1",
        ),
        ("ecdf([1.0], [0.0])", "the weights add up to 0.0"),
        (
            "fill_between(Array([1.0]), Array([1.0]), step=\"steps\")",
            "'steps' is not a step: use 'pre', 'post' or 'mid'",
        ),
    ];
    for (k, (call, message)) in cases.iter().enumerate() {
        let program = format!(
            "from math import nan\n\nimport byplot as plt\n\n\n\
             def main():\n    ax = plt.axes()\n    print(len(ax.artists), nan)\n    ax.{call}\n"
        );
        let (ran, _directory) = run(&format!("plot-no-steps-{k}"), &program)?;
        assert_eq!(ran.status.code(), Some(101), "{call}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
