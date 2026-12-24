//! Plots of data that is hard to draw (roadmap 3.15.20, decision 0046), built and run: values at or
//! below 0 on a logarithmic axis, NaN, infinity, no data and a very narrow range are drawn as
//! matplotlib 3.11 draws them.
//!
//! The reference file in `tests/fixtures/plotting` was written by this program and checked
//! against matplotlib's drawing of the same figure; its `README.md` says how.

use super::{baryon_build, package, stderr};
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

/// Eight plots drawn as the stored reference file, all with a value that a logarithmic axis cannot
/// show: bars and histograms from 0, one on a turned axis and one with a NaN element, error bars
/// that reach 0, a band, an area and a line down past it, images whose cells are not of one size or
/// start below 0, and a limit of 0.
#[test]
fn logarithmic_axes_reach_zero_as_the_reference_file() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/logdata.byn");
    let (ran, plot) = run("plot-hard-log", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting/logdata.svg");
    let expected = fs::read_to_string(stored)?;
    assert!(plot == expected, "the plot is not the reference file");
    Ok(())
}

/// The first and last tick label up the y axis for data without a finite point, for a range a few
/// `f64` wide, for logarithmic limits all below 0 or below the data, and for a tick at 0; and the
/// counts of a histogram with NaN elements, which are left out.
#[test]
fn ranges_and_counts_follow_matplotlib() -> io::Result<()> {
    let program = r#"
import byplot as plt
from byplot import Axes
from math import nan


def ends(ax: Axes) -> Raises[str, OSError | ValueError]:
    ax.savefig("one.svg")
    labels: list[str] = []
    with open("one.svg") as file:
        for line in file.read().split("\n"):
            if line.startswith("<text") and "text-anchor=\"end\"" in line:
                labels.append(line.split(">")[1].split("<")[0].copy())
            elif "<tspan" in line:
                parts = line.split("</tspan>")
                last = parts[len(parts) - 2].split(">")
                labels.append("10^" + last[len(last) - 1])
    return f"{labels[0]} {labels[len(labels) - 1]}"


def main() -> Raises[None, OSError | ValueError]:
    x = Array([0.0, 0.5, 1.0])
    missing = plt.axes()
    missing.plot(x, x * nan)
    print(ends(missing))
    narrow = plt.axes()
    narrow.plot(x, 1.0 + x * 1e-15)
    print(ends(narrow))
    for low, high in [(-2.0, -1.0), (0.0, 0.05), (1000.0, 0.0)]:
        ax = plt.axes()
        ax.plot(x, 10.0 ** (x * 2.0))
        ax.set_yscale("log")
        ax.set_ylim(low, high)
        print(ends(ax))
    ticked = plt.axes()
    ticked.plot(x, 10.0 ** (x * 2.0))
    ticked.set_yscale("log")
    ticked.set_yticks([0.0, 1.0, 100.0])
    print(ends(ticked))
    counts, edges = plt.axes().hist(Array([1.0, nan, 3.0, 3.0, nan]), bins=2)
    print(counts, edges)
"#;
    let (ran, _plot) = run("plot-hard-ranges", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    let expected = [
        "−0.04 0.04",
        "−1.00 1.00",
        "10^0 10^2",
        "10^−2 10^−2",
        "10^0 10^3",
        "10^0 10^2",
        "[1. 2.] [1. 2. 3.]",
    ];
    assert_eq!(printed.lines().collect::<Vec<_>>(), expected);
    Ok(())
}

/// An error bar below 0 stops with matplotlib's words, which would draw the bar upside down.
#[test]
fn a_negative_error_panics() -> io::Result<()> {
    let program = "import byplot as plt\n\n\ndef main():\n    x = Array([1.0, 2.0])\n    \
                   plt.axes().errorbar(x, x, xerr=Array([0.1, -0.2]))\n";
    let (ran, _plot) = run("plot-hard-error", program)?;
    assert_eq!(ran.status.code(), Some(101));
    assert!(stderr(&ran).contains("'xerr' must not contain negative values"));
    Ok(())
}

/// The marker `"D"` is the square `"s"` turned by 45 degrees, as in matplotlib (issue #3131): at 10
/// points its corners are 7.071 from its centre.
#[test]
fn a_diamond_is_a_square_on_a_corner() -> io::Result<()> {
    let program = r#"
import byplot as plt

def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([1.0], [1.0], "D", markersize=10.0)
    ax.savefig("plot.svg")
"#;
    let (ran, plot) = run("plot-hard-diamond", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let path = "M0.000 -7.071L7.071 0.000L0.000 7.071L-7.071 0.000Z";
    assert!(plot.contains(path), "no diamond in {plot}");
    Ok(())
}
