//! The color and size of an axis's label and numbers, the grid lines at minor ticks, and histograms
//! that lie down, add up or are weighted (roadmap 3.15.36), and the
//! colors of markers (3.15.50, decision 0046), built and run. The numbers are matplotlib 3.11.2's.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::{Command, Output};

/// Builds and runs the `main` whose lines are `body`, as the package `name`. `lines(ax, mark)`
/// returns the lines of the SVG file of `ax` that hold `mark`.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, body: &str) -> io::Result<Output> {
    let program = format!(
        r#"import byplot as plt
from math import nan


def lines(ax: plt.Axes, mark: str) -> Raises[list[str], OSError | ValueError]:
    ax.savefig("a.svg")
    with open("a.svg") as file:
        return [line.copy() for line in file.read().split("\n") if mark in line]


def main() -> Raises[None, OSError | ValueError]:
{body}"#
    );
    let directory = package(name, &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Command::new(&executable).current_dir(&directory).output()
}

/// The label and the numbers of one axis take their own color and size, the ticks another, and
/// larger numbers leave room for fewer ticks.
#[test]
fn labels_numbers_and_ticks_take_colors_and_sizes() {
    let body = r##"    ax = plt.axes()
    ax.plot([0.0, 10.0], [0.0, 1.0], color="k")
    ax.set_ylabel("level", color="tab:red", fontsize=14)
    ax.tick_params(axis="y", labelcolor="tab:red", color="g", labelsize=8)
    for line in lines(ax, "level"):
        print(line.count("#d62728"), line.count("font-size=\"14.0\""))
    print(len([1 for line in lines(ax, "#d62728") if "font-size=\"8.0\"" in line]))
    print(len(lines(ax, "#008000")), len(lines(ax, "font-size=\"10.0\"")))
    ax.tick_params(axis="x", labelsize=30, colors="b", rotation=20)
    print(len(lines(ax, "font-size=\"30.0\"")), len(lines(ax, "#0000ff")))
"##;
    let ran = run("plotting-inks", body).unwrap();
    assert_eq!(stderr(&ran), "");
    // One label; six numbers up; six green ticks and six black numbers across; three large ones,
    // at 0, 5 and 10, and their ticks.
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "1 1\n6\n6 6\n3 6\n");
}

/// Lines stand at the minor ticks of a logarithmic axis, and of an even one after
/// `minorticks_on`, and `visible=False` takes them away.
#[test]
fn grid_lines_stand_at_minor_ticks() {
    let body = r##"    ax = plt.axes()
    ax.plot([1.0, 100.0], [0.0, 4.0], color="k")
    ax.set_xscale("log")
    ax.set_xlim(1, 100)
    ax.set_ylim(0, 4)
    ax.grid(which="minor", color="#00ffff", linewidth=0.5)
    print(len(lines(ax, "#00ffff")), len(lines(ax, "#b0b0b0")))
    ax.minorticks_on()
    print(len(lines(ax, "#00ffff")))
    ax.grid(which="both", axis="y", color="#ff00ff")
    print(len(lines(ax, "#00ffff")), len(lines(ax, "#ff00ff")))
    ax.grid(False, which="minor")
    print(len(lines(ax, "#00ffff")), len(lines(ax, "#ff00ff")))
"##;
    let ran = run("plotting-minor-grid", body).unwrap();
    assert_eq!(stderr(&ran), "");
    // 2 to 9 and 20 to 90 across; then also 32 up, four between each two of the nine numbers.
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "16 0\n48\n16 41\n0 9\n"
    );
}

/// The heights matplotlib returns for the same data, and bars that lie along y.
#[test]
fn histograms_add_up_weigh_and_lie_down() {
    let body = r#"    x = Array([0.0, 1.0, 1.0, 2.0, 3.0, 3.0, 3.0, 4.0, nan])
    w = Array([1.0, 0.5, 0.5, 2.0, 1.0, 1.0, 1.0, 0.25, 9.0])
    ax = plt.axes()
    print(ax.hist(x, 4, cumulative=True)[0])
    print(ax.hist(x, 4, cumulative=True, density=True)[0])
    print(ax.hist(x, 4, weights=w)[0])
    print(ax.hist(x, 4, weights=w, density=True, cumulative=True)[0])
    print(ax.hist(x, [0.0, 1.0, 4.0], weights=w)[0])
    ax = plt.axes()
    ax.hist(x, 4, orientation="horizontal", histtype="stepfilled")
    print(ax.artists[0].x, ax.artists[0].y, ax.artists[0].widths)
    ax.text(1, 2, "a")
    i = 1
    ax.text(i, 2.5, "b", ha="center")
    ax.text(2.5, i, "c", rotation=90)
    ax.set_xticks([i, 2 * i], ["one", "two"], rotation=30, ha="right")
    ax.set_yticks(Array([0, 2, 4]), rotation=30)
    print(len(lines(ax, "rotate(-30")), len(lines(ax, ">b</text>")))
"#;
    let ran = run("plotting-hist-forms", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
[1. 3. 4. 8.]
[0.125 0.375 0.5   1.   ]
[1.   1.   2.   3.25]
[0.13793103 0.27586207 0.55172414 1.        ]
[1.   6.25]
[0. 0. 0. 0.] [0. 1. 2. 3.] [1. 2. 1. 4. 1. 1. 1. 1.]
5 1
"
    );
}

/// The markers of `plot` and `errorbar` are filled in one color and edged in another, `"none"`
/// leaves either out, and the legend's sample has the same look.
#[test]
fn markers_take_colors_and_edges_of_their_own() {
    let body = r##"    x = Array([1.0, 2.0])
    looks = [("w", "", 1.0), ("none", "r", 2.0), ("", "None", 1.0), ("none", "none", 1.0)]
    for face, rim, width in looks:
        ax = plt.axes()
        ax.plot(
            x, x, "o", markerfacecolor=face, markeredgecolor=rim, markeredgewidth=width, label="a",
        )
        ax.legend()
        for line in lines(ax, "<defs>"):
            print(line[line.find("fill="):].removesuffix("/></defs>"))
    ax = plt.axes()
    ax.errorbar(
        x, x, yerr=0.1, fmt="s", markerfacecolor="y", markeredgewidth=3.0, capsize=2.0,
        uplims=Array([True, False]),
    )
    ax.semilogy(x, x, "+", markeredgewidth=2.5)
    for line in lines(ax, "<defs>"):
        print(line[line.find("fill="):].removesuffix("/></defs>"))
"##;
    let ran = run("plotting-marker-colors", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        r##"fill="#ffffff" stroke="#1f77b4" stroke-width="1.0"
fill="#ffffff" stroke="#1f77b4" stroke-width="1.0"
fill="none" stroke="#ff0000" stroke-width="2.0"
fill="none" stroke="#ff0000" stroke-width="2.0"
fill="#1f77b4" stroke="#1f77b4" stroke-width="0.0"
fill="#1f77b4" stroke="#1f77b4" stroke-width="0.0"
fill="none" stroke="#1f77b4" stroke-width="0.0"
fill="none" stroke="#1f77b4" stroke-width="0.0"
fill="#1f77b4" stroke="#1f77b4" stroke-width="3.0"
fill="#1f77b4" stroke="#1f77b4" stroke-width="3.0"
fill="#bfbf00" stroke="#1f77b4" stroke-width="3.0"
fill="#ff7f0e" stroke="#ff7f0e" stroke-width="2.5"
"##
    );
}

/// What matplotlib raises `ValueError` for stops the program with words that say what is wrong.
#[test]
fn wrong_choices_are_named() {
    let cases = [
        (
            "ax.grid(which=\"all\")",
            "grid's which must be 'major', 'minor' or 'both'",
        ),
        (
            "ax.set_xlabel(\"x\", fontsize=0)",
            "fontsize (0.0) is not a size",
        ),
        (
            "ax.tick_params(labelsize=-1)",
            "labelsize (-1.0) is not a size",
        ),
        (
            "ax.hist([1.0, 2.0], orientation=\"up\")",
            "'up' is not an orientation: use 'vertical' or 'horizontal'",
        ),
        (
            "ax.tick_params(length=-1)",
            "-1.0 points is not a tick's size",
        ),
        (
            "ax.hist([1.0, 2.0], weights=Array([1.0]))",
            "weights should have the same shape as x",
        ),
    ];
    for (k, (line, message)) in cases.iter().enumerate() {
        let body = format!("    ax = plt.axes()\n    {line}\n");
        let ran = run(&format!("plotting-ink-faults-{k}"), &body).unwrap();
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
}
