//! The finishing touches of a plot (roadmap 3.15.18, decision 0046), built and run: ticks, gaps,
//! turned text, stars, histograms as steps and legends without a box draw as matplotlib 3.11's do.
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

/// Six plots that touch, drawn as the stored reference file: histograms as steps, filled and with
/// edges, beside bars with edges; legends in three sizes, one without a box; stars and sideways
/// triangles; ticks inside, across and on the far edges, with minor ones on even and logarithmic
/// axes; text turned upwards, in one line, two and a box; and labels hidden by the axes below.
#[test]
fn touches_are_drawn_as_the_reference_file() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/touches.byn");
    let (ran, plot) = run("plot-touches", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting/touches.svg");
    let expected = fs::read_to_string(stored)?;
    assert!(plot == expected, "the plot is not the reference file");
    Ok(())
}

/// Minor ticks fall where matplotlib's `AutoMinorLocator` puts them: five parts between ticks 1 or
/// 5 times a power of ten apart, four between those 2 apart, whichever way the axis runs, and none
/// beside a single tick. Ticks a program gives in any order, or twice, count once and in theirs;
/// ones so close that the axis would need more than 1,000 marks, which once took for ever, get
/// none. Contour levels in a list draw what an array of them does, and a star is drawn in PNG and
/// PDF files as well.
#[test]
fn minor_ticks_and_level_lists_follow_matplotlib() -> io::Result<()> {
    let program = r#"
import byplot as plt


def saved(low: f64, high: f64, ticks: list[f64]) -> Raises[int, OSError | ValueError]:
    ax = plt.axes()
    ax.set_xlim(low, high)
    ax.set_ylim(0, 1)
    if len(ticks) > 0:
        ax.set_xticks(ticks)
        ax.set_xlim(low, high)
    ax.set_yticks(Array.zeros(0))
    ax.minorticks_on()
    ax.savefig("ticks.svg")
    with open("ticks.svg") as file:
        return file.read().count("stroke-width=\"0.6\"")


def contours(listed: bool) -> Raises[str, OSError | ValueError]:
    x = Array.linspace(-1.0, 1.0, 9)
    z = Array([[a * a - b for a in x] for b in x])
    ax = plt.axes()
    if listed:
        ax.contourf(x, x, z, levels=[-1, 0, 1])
        ax.contour(x, x, z, levels=[0.5, 1], colors="k")
        ax.contour(z, levels=[0.25])
    else:
        ax.contourf(x, x, z, levels=Array([-1.0, 0.0, 1.0]))
        ax.contour(x, x, z, levels=Array([0.5, 1.0]), colors="k")
        ax.contour(z, levels=Array([0.25]))
    ax.savefig("contours.svg")
    with open("contours.svg") as file:
        return file.read()


def main() -> Raises[None, OSError | ValueError]:
    print(saved(0, 10, []), saved(0, 5, []), saved(5, 0, []), saved(0, 1, [0]))
    print(saved(0, 10, [1, 1]), saved(0, 10, [5, 0, 10]), saved(0, 10, [0, 2, 4, 6]))
    print(saved(0, 10, [0, 1e-12]))
    print(contours(True) == contours(False))
    ax = plt.axes()
    ax.plot([1, 2], [3, 4], "*")
    ax.savefig("star.png")
    ax.savefig("star.pdf")
"#;
    let (ran, _plot) = run("plot-touches-minor", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert_eq!(printed, "15 20 20 0\n0 8 17\n0\nTrue\n");
    Ok(())
}

/// What matplotlib raises `ValueError` for, or `byplot` lacks, panics with what works.
#[test]
fn unknown_settings_panic() -> io::Result<()> {
    let cases = [
        (
            "marker",
            "ax.plot([1, 2], [1, 2], marker=\"P\")\n    ax.savefig(\"plot.svg\")",
            "'P' is not a marker",
        ),
        (
            "angle",
            "ax.text(1, 2, \"a\", rotation=45)",
            "text is turned by 0 or 90 degrees, not 45.0",
        ),
        (
            "direction",
            "ax.tick_params(direction=\"up\")",
            "'up' is not a direction: use 'in', 'out' or 'inout'",
        ),
        (
            "which",
            "ax.tick_params(which=\"all\")",
            "tick_params's which must be 'major', 'minor' or 'both'",
        ),
        (
            "histtype",
            "ax.hist([1, 2], histtype=\"bars\")",
            "'bars' is not a histtype: use 'bar', 'step' or 'stepfilled'",
        ),
        (
            "edge",
            "fig = plt.subplots()\n    fig.subplots_adjust(left=0.9, right=0.1)",
            "left cannot be >= right",
        ),
        (
            "size",
            "ax.legend(fontsize=0)",
            "fontsize (0.0) is not a size",
        ),
    ];
    for (name, body, message) in cases {
        let program = format!(
            "import byplot as plt\n\n\ndef main() -> Raises[None, OSError | ValueError]:\n    \
             ax = plt.axes()\n    {body}\n"
        );
        let (ran, _plot) = run(&format!("plot-touches-{name}"), &program)?;
        assert_eq!(ran.status.code(), Some(101), "{name}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
