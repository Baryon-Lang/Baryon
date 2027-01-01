//! Points counted in a honeycomb of cells, `hexbin` of `byplot` (roadmap 3.15.65, decision 0046),
//! built and run: the cells, their places and their values are matplotlib 3.11.2's.

use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::{Command, Output};

/// Builds `program` as the package `name` and runs it there. Returns what it printed, and where the
/// files that it wrote are.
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

/// The numbers of `text`, which spaces part.
fn numbers(text: &str) -> Vec<f64> {
    text.split_whitespace()
        .filter_map(|word| word.parse().ok())
        .collect()
}

/// The middles of the six-sided shapes that the SVG file `svg` holds, in the order drawn.
fn middles(svg: &str) -> Vec<(f64, f64)> {
    let mut found = Vec::new();
    for line in svg.lines() {
        let Some(path) = line
            .split_once("<path d=\"M")
            .and_then(|(_, rest)| rest.split_once("Z\""))
            .map(|(path, _)| path)
        else {
            continue;
        };
        let at = numbers(&path.replace('L', " "));
        if at.len() == 12 {
            let across: f64 = at.iter().step_by(2).sum();
            let down: f64 = at.iter().skip(1).step_by(2).sum();
            found.push((across / 6.0, down / 6.0));
        }
    }
    found
}

/// Six plots of 300 points have matplotlib's cells in matplotlib's places: counted, counted with a
/// least number, the means and the sums of values, in a part of the plane with logarithmic colors,
/// and on logarithmic axes.
#[test]
fn hexagons_follow_matplotlib() -> io::Result<()> {
    let program = r#"
import byplot as plt


def show(ax: plt.Axes, name: str) -> Raises[None, OSError | ValueError]:
    ax.savefig(name)
    shown = ax.images[0].copy()
    values = [value for value in shown.data.flatten() if value == value]
    if shown.log:
        values = [10.0**value for value in values]
    low = 10.0**shown.vmin if shown.log else shown.vmin
    high = 10.0**shown.vmax if shown.log else shown.vmax
    print(len(values), low, high)
    for k in range(0, len(values), 3):
        print(values[k])


def total(values: Array[f64, 1]) -> f64:
    return values.sum()


def main() -> Raises[None, OSError | ValueError]:
    k = Array.arange(300).astype(f64)
    x = k * 0.618034 % 1.0 * 4.0
    y = k * 0.414214 % 1.0 * x
    c = k * 0.732051 % 1.0 - 0.5
    ax = plt.axes()
    ax.hexbin(x, y, gridsize=8)
    show(ax, "0.svg")
    ax = plt.axes()
    ax.hexbin(x, y, gridsize=(5, 4), mincnt=2)
    show(ax, "1.svg")
    ax = plt.axes()
    ax.hexbin(x, y, c, 7)
    show(ax, "2.svg")
    ax = plt.axes()
    ax.hexbin(x, y, C=c, gridsize=(4, 4), reduce_C_function=total, mincnt=3)
    show(ax, "3.svg")
    ax = plt.axes()
    ax.hexbin(x, y, gridsize=6, extent=(1.0, 2.0, 0.0, 1.5), bins="log")
    show(ax, "4.svg")
    ax = plt.axes()
    ax.hexbin(x + 0.01, y + 0.01, gridsize=6, xscale="log", yscale="log")
    show(ax, "5.svg")
"#;
    let (ran, directory) = run("plot-hexagons", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    let mut lines = printed.lines();
    let mut expected = include_str!("../fixtures/plotting/matplotlib_hexagons.txt").lines();
    for plot in 0..6 {
        let drawn = middles(&fs::read_to_string(directory.join(format!("{plot}.svg")))?);
        let ours = numbers(lines.next().unwrap_or_default());
        let theirs = numbers(expected.next().unwrap_or_default());
        assert_eq!(ours.len(), theirs.len(), "plot {plot}");
        for (one, other) in ours.iter().zip(&theirs) {
            assert!((one - other).abs() < 2e-6, "{plot}: {ours:?} {theirs:?}");
        }
        for place in drawn.iter().step_by(3) {
            let ours = numbers(lines.next().unwrap_or_default());
            let theirs = numbers(expected.next().unwrap_or_default());
            let near = (place.0 - theirs[0]).abs() < 0.02 && (place.1 - theirs[1]).abs() < 0.02;
            assert!(near, "{plot}: {place:?} {theirs:?}");
            assert!(
                (ours[0] - theirs[2]).abs() < 2e-6,
                "{plot}: {ours:?} {theirs:?}"
            );
        }
    }
    assert_eq!((lines.next(), expected.next()), (None, None));
    Ok(())
}

/// Points without a place are left out, no points and one point draw, a scale of colors applies and
/// shows on the colorbar, edges have their color, an axis may run the other way, and every format
/// is written.
#[test]
fn hexagons_take_odd_points_and_settings() -> io::Result<()> {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    absent = float("nan")
    ax = plt.axes()
    ax.hexbin(Array([0.0, absent, 1.0, 2.0]), Array([0.0, 1.0, absent, 3.0]), gridsize=2)
    print(ax.images[0].data.sum(), ax.images[0].data.size)
    ax = plt.axes()
    ax.hexbin(Array.zeros(0), Array.zeros(0), gridsize=3)
    print(ax.images[0].data.sum(), ax.images[0].data.size)
    ax.savefig("none.png")
    ax = plt.axes()
    ax.hexbin(Array([5.0]), Array([7.0]), Array([2.5]), 4)
    print(ax.images[0].data)
    x = Array([0.0, 0.1, 1.0, 1.0, 1.0])
    ax = plt.axes()
    ax.hexbin(
        x, x, Array([1.0, absent, -3.0, -1.0, 2.0]), 4, norm=plt.CenteredNorm(),
        edgecolors="red", linewidths=2.5, zorder=3, alpha=0.5,
    )
    ax.invert_xaxis()
    ax.invert_yaxis()
    ax.colorbar(label="mean")
    ax.savefig("plot.svg")
    ax.savefig("plot.png")
    ax.savefig("plot.pdf")
"#;
    let (ran, directory) = run("plot-hexagons-odd", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert_eq!(printed, "2.0 8\n0.0 11\n[[2.5]]\n");
    let plot = fs::read_to_string(directory.join("plot.svg"))?;
    assert_eq!(middles(&plot).len(), 2, "{plot}");
    assert_eq!(plot.matches("stroke=\"#ff0000\"").count(), 2, "{plot}");
    assert!(plot.contains(">mean<"), "{plot}");
    Ok(())
}

/// Points drawn after a honeycomb lie on top of its cells, as in matplotlib.
#[test]
fn points_lie_on_the_cells() -> io::Result<()> {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 1.0, 50)
    ax = plt.axes()
    ax.hexbin(x, x * x, gridsize=10, alpha=0.5)
    ax.scatter(x[:3].copy(), x[:3].copy(), color="r")
    ax.savefig("plot.svg")
"#;
    let (ran, directory) = run("plot-hexagons-under", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let svg = fs::read_to_string(directory.join("plot.svg"))?;
    let last = svg.rfind("fill-opacity=\"0.5\"");
    assert!(last.is_some() && last < svg.find("<use "), "{last:?}");
    Ok(())
}

/// What matplotlib raises `ValueError` for panics, and a count of `bins` says what works.
#[test]
fn wrong_hexagons_panic() -> io::Result<()> {
    let cases = [
        (
            "size",
            "gridsize=(0, 3)",
            "gridsize must be at least 1, not (0, 3)",
        ),
        (
            "ends",
            "extent=(1.0, 0.0, 0.0, 1.0)",
            "In extent, xmax must be greater than xmin",
        ),
        (
            "log",
            "xscale=\"log\"",
            "x contains non-positive values, so cannot be log-scaled",
        ),
        (
            "bins",
            "bins=\"auto\"",
            "'auto' is not built: hexbin's bins is 'log' or left out",
        ),
        (
            "values",
            "C=Array([1.0])",
            "hexbin has 2 points but 1 values C",
        ),
    ];
    for (name, setting, message) in cases {
        let program = format!(
            "import byplot as plt\n\n\ndef main() -> None:\n    ax = plt.axes()\n    \
             ax.hexbin(Array([0.0, 1.0]), Array([0.0, 1.0]), {setting})\n"
        );
        let (ran, _directory) = run(&format!("plot-hexagons-{name}"), &program)?;
        assert_eq!(ran.status.code(), Some(101), "{name}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
