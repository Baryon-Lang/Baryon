//! Numbers on bars, a color for each bar, and errors that differ on the two sides of a point
//! (roadmap 3.15.33, decision 0046), built and run. The places are matplotlib 3.11.2's.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::{Command, Output};

/// Builds and runs the `main` whose lines are `body`, as the package `name`. `texts(ax)` prints
/// what stands on `ax` after its ticks: each text, where it stands and its anchor.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, body: &str) -> io::Result<Output> {
    let program = format!(
        r#"import byplot as plt
from math import nan


def texts(ax: plt.Axes, ticks: int) -> Raises[None, OSError | ValueError]:
    ax.savefig("a.svg")
    with open("a.svg") as file:
        for line in file.read().split("<text ")[ticks + 1:]:
            parts = line.split("\"")
            print(parts[1], parts[3], parts[9], line.split(">")[1].split("<")[0])


def main() -> Raises[None, OSError | ValueError]:
{body}"#
    );
    let directory = package(name, &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Command::new(&executable).current_dir(&directory).output()
}

/// The number stands in the middle of a bar or past its end or its error bar, `padding` points
/// away, on the other side for a bar that reaches down, and a NaN has none. matplotlib's texts
/// have their sides at the same x to the hundredth of a point.
#[test]
fn numbers_stand_on_bars_where_matplotlib_writes_them() {
    let body = r#"    x = Array([0.0, 1.0, 2.0])
    lower = Array([3.5, -2.0, 4.25])
    ax = plt.axes()
    below = ax.bar(x, lower)
    above = ax.bar(x, Array([1.0, 2.5, nan]), bottom=lower, yerr=Array([0.5, 0.25, 1.0]))
    ax.bar_label(below, label_type="center")
    ax.bar_label(above, padding=3.0, fmt="%.1f K")
    ax.set_ylim(-3, 10)
    texts(ax, 14)
    print(above.datavalues, above.orientation)
    ax = plt.axes()
    level = ax.barh(["a", "b"], [3.25, -7.125], color=["c", "m"])
    ax.bar_label(level, fmt=lambda v: f"{v:.2f}", padding=2.0)
    ax.invert_xaxis()
    ax.bar_label(level, ["p", "q"])
    texts(ax, 7)
    print(level.orientation)
"#;
    let ran = run("plotting-bar-labels", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
120.212 212.948 middle 3.5
236.160 269.241 middle -2
352.108 205.272 middle 4.25
120.212 138.420 middle 1.0 K
236.160 225.419 middle 2.5 K
[1.  2.5 nan] vertical
75.833 244.326 start 3.25
396.487 109.926 end -7.12
73.833 244.326 end p
398.487 109.926 start q
horizontal
"
    );
}

/// A list of colors gives each bar its own, in turn, and a list of names goes into the legend but
/// for those that begin with `_`. The cycle of colors stays where it was.
#[test]
fn bars_take_a_color_and_a_name_each() {
    let body = r##"    ax = plt.axes()
    names = ["a", "b", "c"]
    ax.bar(names, [1, 2, 3], color=["tab:red", "tab:green"], label=["red", "green", "_red"])
    ax.bar(names, [1.0, 2.0, 3.0], color=["k"])
    ax.bar(names, Array([1, 2, 3]), color=["k"])
    ax.bar(names, Array([1.0, 2.0, 3.0]), color=["none"], edgecolor="k", bottom=Array.ones(3))
    ax.barh(names, [1, 2, 3], color=["y", "b"], label=["x", "y", "z"])
    ax.barh(names, [1.0, 2.0, 3.0], color=["y"], left=[1.0, 1.0, 1.0])
    ax.barh(names, Array([1.0, 2.0, 3.0]), color=["y"])
    ax.bar(names, [1, 1, 1])
    for k in [0, 1, 2, 3, 9, 12, 13, 21]:
        one = ax.artists[k].copy()
        print(one.label, one.color, one.edge, one.x, one.y)
    ax.legend()
    ax.savefig("a.svg")
    with open("a.svg") as file:
        said = [part.split("<")[0][1:] for part in file.read().split("fill=\"#000000\"")[1:] if part[0] == ">"]
    print(said)
"##;
    let ran = run("plotting-bar-colors", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
red #d62728 none [-0.4] [1.]
green #2ca02c none [0.6] [2.]
_red #d62728 none [1.6] [3.]
 #000000 none [-0.4] [1.]
 none #000000 [-0.4] [1.]
x #bfbf00 none [0.] [-0.4]
y #0000ff none [0.] [0.6]
 #1f77b4 none [-0.4  0.6  1.6] [1. 1. 1.]
['a', 'b', 'c', 'a', 'b', 'c', 'red', 'green', 'x', 'y', 'z']
"
    );
}

/// A bar of `errorbar` reaches as far as its own error on each side, for a list of two arrays and
/// for an array of two rows.
#[test]
fn errors_differ_on_the_two_sides_of_a_point() {
    let body = r#"    t = Array([1.0, 2.0])
    y = Array([4.0, 2.5])
    low = Array([0.5, 0.25])
    high = Array([1.0, 0.0])
    both = Array([[0.5, 0.25], [1.0, 0.0]])
    ax = plt.axes()
    ax.errorbar(t, y, yerr=[low.copy(), high.copy()], fmt="o")
    ax.errorbar(t, y, yerr=both, fmt="o")
    ax.errorbar(t, y, xerr=[low.copy(), high.copy()], fmt="o")
    ax.errorbar(t, y, xerr=both, fmt="o")
    ax.errorbar(t, y, xerr=[high.copy(), low.copy()], yerr=[low.copy(), high.copy()], fmt="o")
    for k in [0, 2, 4, 6, 8, 9]:
        print(ax.artists[k].x, ax.artists[k].y)
"#;
    let ran = run("plotting-two-errors", body).unwrap();
    assert_eq!(stderr(&ran), "");
    let upright = "[ 1.  1. nan  2.  2. nan] [3.5  5.    nan 2.25 2.5   nan]\n";
    let level = "[0.5  2.    nan 1.75 2.    nan] [4.  4.  nan 2.5 2.5 nan]\n";
    let turned = "[0.   1.5   nan 2.   2.25  nan] [4.  4.  nan 2.5 2.5 nan]\n";
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        format!("{upright}{upright}{level}{level}{turned}{upright}")
    );
}

/// What matplotlib raises an error for stops the program with words that say what is wrong.
#[test]
fn wrong_labels_colors_and_errors_are_named() {
    let bars = "    ax = plt.axes()\n    bars = ax.bar([\"a\", \"b\"], [1, 2])\n";
    let cases = [
        (
            "ax.bar_label(bars, [\"one\"])",
            "bar_label needs a label for each bar: 2, not 1",
        ),
        (
            "ax.bar_label(bars, label_type=\"top\")",
            "'top' is not a valid value for label_type: use 'edge' or 'center'",
        ),
        ("ax.bar_label(bars, fmt=\"{}\")", "bar_label's fmt: "),
        (
            "ax.bar([\"a\", \"b\"], [1, 2], color=[\"r\"], label=[\"x\"])",
            "number of labels (1) does not match number of bars (2).",
        ),
        (
            "ax.errorbar(Array([1.0]), Array([1.0]), yerr=[Array([0.1])])",
            "'yerr' must be one set of errors or two, [low, high], not 1",
        ),
        (
            "ax.errorbar(Array([1.0]), Array([1.0]), xerr=[Array([0.1]), Array([-0.1])])",
            "'xerr' must not contain negative values",
        ),
    ];
    for (k, (line, message)) in cases.iter().enumerate() {
        let ran = run(
            &format!("plotting-bar-faults-{k}"),
            &format!("{bars}    {line}\n"),
        )
        .unwrap();
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
}
