//! Plots at the edges of their arguments (roadmap 1.9.1326, 1.9.1330 to 1.9.1332, 1.9.2027
//! and 1.9.2154), built and run: `errorbar` with its default format, axes near the largest `f64`,
//! text smaller than a point, marks whose size is not a length, images with no cells, and lines and
//! shapes through the corners of the axes, which stopped the program or wrote a broken file.
//! The arguments that panic are in `plotting_figures.rs`.

use super::{baryon_build, package, stderr};
use std::fs;
use std::process::Command;

/// Draws each edge case to its own file.
const PROGRAM: &str = r#"import byplot as plt


def limits(low: f64, high: f64, scale: str, fname: str) -> Raises[None, OSError | ValueError]:
    """Writes to `fname` a plot whose x axis is fixed from `low` to `high` in `scale`."""
    ax = plt.axes()
    ax.plot(Array([1.0, 10.0]), Array([1.0, 10.0]))
    ax.set_xscale(scale)
    ax.set_xlim(low, high)
    ax.savefig(fname)


def data(low: f64, high: f64, scale: str, fname: str) -> Raises[None, OSError | ValueError]:
    """Writes to `fname` a line from `low` to `high` on an x axis in `scale` that follows it."""
    ax = plt.axes()
    ax.plot(Array([low, high]), Array([1.0, 2.0]))
    ax.set_xscale(scale)
    ax.savefig(fname)


def bars(fmt: str | None, fname: str) -> Raises[None, OSError | ValueError]:
    """Writes to `fname` points with error bars in the format `fmt`, or the default one."""
    ax = plt.axes()
    x = Array([1.0, 2.0, 3.0])
    if fmt is None:
        ax.errorbar(x, x, yerr=0.5 * x)
    else:
        ax.errorbar(x, x, yerr=0.5 * x, fmt=fmt)
    ax.savefig(fname)


def text(fontsize: f64, fname: str) -> Raises[None, OSError | ValueError]:
    """Writes to `fname` a word `fontsize` points tall."""
    ax = plt.axes()
    ax.text(0.5, 0.5, "hi", fontsize=fontsize)
    ax.savefig(fname)


def main() -> Raises[None, OSError | ValueError]:
    bars(None, "bars.svg")
    bars("-", "bars-line.svg")
    limits(1e307, 1e308, "log", "log-limits.svg")
    limits(0.0, 1.7e308, "linear", "wide-limits.svg")
    data(1e300, 1.7e308, "log", "log-data.svg")
    data(1e308, 1.0000000001e308, "linear", "narrow-data.svg")
    data(5e-324, 1e308, "log", "log-every.svg")
    data(5e-324, 5e-324, "log", "log-least.svg")
    data(1.7e308, 1.7e308, "log", "log-most.svg")
    text(-5.0, "negative.png")
    text(1.0, "one.png")
    text(1e300, "huge.png")
    for rows, columns in [(0, 0), (3, 0), (0, 3)]:
        fig = plt.subplots(1, 2)
        fig.axes[0].imshow(Array.zeros((rows, columns)))
        fig.axes[1].imshow(Array.zeros((rows, columns)), extent=(0.0, 1.0, 0.0, 1.0))
        fig.savefig(f"image-{rows}-{columns}.svg")
        fig.savefig(f"image-{rows}-{columns}.png")
        fig.savefig(f"image-{rows}-{columns}.pdf")
"#;

/// The text of each label in the SVG file `drawn`, in order, a power's exponent after a `^`.
/// The unlabelled ticks' empty labels are left out.
fn labels(drawn: &str) -> Vec<String> {
    drawn
        .lines()
        .filter(|line| line.starts_with("<text"))
        .map(|line| {
            let mut label = String::new();
            for piece in line.replace("</tspan><tspan", "</tspan>^<tspan").split('<') {
                label.push_str(piece.split_once('>').map_or("", |(_, text)| text));
            }
            label
        })
        .filter(|label| !label.is_empty())
        .collect()
}

/// `errorbar`'s default format joins the points as `"-"` does; axes up to the largest `f64` are
/// labelled as matplotlib 3.11 labels them where it can, and drawn where it fails with
/// `OverflowError`; a font size below 1 is drawn at 1, as in matplotlib; and an image with no
/// rows or no columns embeds no image.
#[test]
fn plots_at_the_edges_of_their_arguments_draw() {
    let directory = package("plotting-edges", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    let svg = |name: &str| fs::read_to_string(directory.join(name)).unwrap();
    let bytes = |name: &str| fs::read(directory.join(name)).unwrap();

    assert_eq!(svg("bars.svg"), svg("bars-line.svg"));

    assert_eq!(labels(&svg("log-limits.svg"))[..2], ["10^307", "10^308"]);
    assert_eq!(
        labels(&svg("wide-limits.svg"))[..10],
        [
            "0.0", "0.2", "0.4", "0.6", "0.8", "1.0", "1.2", "1.4", "1.6", "1e308"
        ]
    );
    let decades: Vec<String> = (300..=308).map(|power| format!("10^{power}")).collect();
    assert_eq!(labels(&svg("log-data.svg"))[..9], decades);
    assert!(labels(&svg("narrow-data.svg")).contains(&"1e298+1e308".to_owned()));

    // From the least `f64` above 0 to near the largest (roadmap 1.9.1358).
    assert!(labels(&svg("log-every.svg")).contains(&"10^301".to_owned()));
    for name in ["log-every.svg", "log-least.svg", "log-most.svg"] {
        let drawn = svg(name);
        assert!(!drawn.contains("inf") && !drawn.contains("nan"), "{name}");
    }

    assert_eq!(bytes("negative.png"), bytes("one.png"));

    for shape in ["0-0", "3-0", "0-3"] {
        assert!(!svg(&format!("image-{shape}.svg")).contains("<image"));
        let page = bytes(&format!("image-{shape}.pdf"));
        assert!(!String::from_utf8_lossy(&page).contains("/Subtype /Image"));
    }
}

/// Draws one kind of mark, a legend of it included, at one size to `<kind>-<name>.svg`, for sizes
/// that are not a length and for 0.
const SIZES: &str = r#"import byplot as plt
from math import inf, nan


def draw(kind: str, size: f64, fname: str) -> Raises[None, OSError | ValueError]:
    """Writes to `fname` a plot of `kind` whose mark is `size` points across or wide."""
    x = Array([1.0, 2.0, 3.0])
    ax = plt.axes()
    if kind == "marker":
        ax.plot(x, x, marker="o", linestyle="", markersize=size, label="a")
        ax.legend()
    elif kind == "line":
        ax.plot(x, x, linewidth=size, label="a")
        ax.legend()
    elif kind == "scatter":
        ax.scatter(x, x, s=size, label="a")
    elif kind == "cap":
        ax.errorbar(x, x, yerr=0.1 * x, fmt="o", capsize=size)
    elif kind == "contour":
        z = Array([[-1.0, 1.0, 2.0], [1.0, 2.0, 3.0], [2.0, 3.0, 4.0]])
        ax.contour(x, x, z, linewidths=size)
    else:
        ax.add_patch(plt.Circle((2.0, 2.0), 1.0, linewidth=size))
    ax.set_xlim(0.0, 4.0)
    ax.set_ylim(0.0, 4.0)
    ax.savefig(fname)


def main() -> Raises[None, OSError | ValueError]:
    sizes = [("zero", 0.0), ("nan", nan), ("inf", inf), ("negative", -4.0), ("huge", 1e300)]
    for kind in ["marker", "line", "scatter", "cap", "contour", "patch"]:
        for name, size in sizes:
            for format in ["svg", "png", "pdf"]:
                draw(kind, size, f"{kind}-{name}.{format}")
"#;

/// A marker, line, cap or outline whose size is NaN, infinite or negative draws nothing, as one of
/// size 0 does and as matplotlib does, and no file holds a number that is not one, as the SVG and
/// PDF files did (roadmap 1.9.2027, issue #1926).
#[test]
fn a_mark_whose_size_is_not_a_length_draws_nothing() {
    let directory = package("plotting-sizes", &[("main.byn", SIZES)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    let bytes = |name: String| fs::read(directory.join(name)).unwrap();
    for kind in ["marker", "line", "scatter", "cap", "contour", "patch"] {
        for format in ["svg", "png", "pdf"] {
            let nothing = bytes(format!("{kind}-zero.{format}"));
            for name in ["nan", "inf", "negative"] {
                let drawn = bytes(format!("{kind}-{name}.{format}"));
                assert!(drawn == nothing, "{kind} {name} {format}");
            }
        }
        let huge = String::from_utf8(bytes(format!("{kind}-huge.svg"))).unwrap();
        assert!(!huge.contains("inf") && !huge.contains("nan"), "{kind}");
    }
}

/// Draws bars and text at places and of sizes that are not numbers, beside the same axes without
/// them.
const NOWHERE: &str = r#"import byplot as plt
from math import inf, nan


def bars(x: f64, height: f64, width: f64, fname: str) -> Raises[None, OSError | ValueError]:
    """Writes to `fname` two sets of bars, one of them the bar `x`, `height` and `width`."""
    ax = plt.axes()
    ax.bar(Array([2.0]), Array([1.0]), label="a", color="C0")
    ax.bar(Array([x]), Array([height]), width=width, color="C1")
    ax.legend()
    ax.savefig(fname)


def words(x: f64, y: f64, fname: str) -> Raises[None, OSError | ValueError]:
    """Writes to `fname` a line and a word at `(x, y)`."""
    ax = plt.axes()
    ax.plot(Array([0.0, 1.0]), Array([0.0, 1.0]))
    if x != 5.0:
        ax.text(x, y, "hi")
    ax.savefig(fname)


def main() -> Raises[None, OSError | ValueError]:
    for format in ["svg", "png", "pdf"]:
        bars(nan, 1.0, 0.8, f"bar-1.{format}")
        bars(1.0, nan, 0.8, f"bar-2.{format}")
        bars(1.0, -inf, 0.8, f"bar-3.{format}")
        bars(1.0, 1.0, inf, f"bar-4.{format}")
        bars(1.0, 1.0, nan, f"bar-5.{format}")
        words(5.0, 5.0, f"word-none.{format}")
        words(nan, 0.5, f"word-1.{format}")
        words(0.5, inf, f"word-2.{format}")
"#;

/// A bar or a text whose place, height or width is NaN or infinite draws nothing, as in
/// matplotlib: only the other bar is drawn. The SVG and PDF files used to hold `NaN` and `inf`
/// (roadmap 1.9.1357, issue #1975).
#[test]
fn bars_and_text_with_no_place_draw_nothing() {
    let directory = package("plotting-nowhere", &[("main.byn", NOWHERE)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    let bytes = |name: String| fs::read(directory.join(name)).unwrap();
    for format in ["svg", "png", "pdf"] {
        for case in 1..=2 {
            let same =
                bytes(format!("word-{case}.{format}")) == bytes(format!("word-none.{format}"));
            assert!(same, "word {case} {format}");
        }
        for case in 2..=5 {
            let same = bytes(format!("bar-{case}.{format}")) == bytes(format!("bar-1.{format}"));
            assert!(same, "bar {case} {format}");
        }
    }
    let drawn = String::from_utf8(bytes("bar-1.svg".to_owned())).unwrap();
    assert!(!drawn.contains("nan") && !drawn.contains("inf"));
    let bars = |drawn: &str| drawn.matches("clip-path=\"url(#axes)\" fill=").count();
    assert_eq!(bars(&drawn), 1);
}

/// Draws lines, and then filled triangles, that leave the axes near each of their four corners.
const CORNERS: &str = r#"from math import cos, sin

import byplot as plt


def draw(filled: bool, middle_x: f64, middle_y: f64) -> Raises[None, OSError | ValueError]:
    """Writes a PNG file of 300 lines, or triangles if `filled`, around a corner of the axes."""
    ax = plt.axes()
    for k in range(300):
        x = 0.3 * cos(0.021 * k)
        y = 0.3 * sin(0.021 * k)
        across = Array([middle_x + x, middle_x - x, middle_x + 0.5 * y])
        down = Array([middle_y + y, middle_y - y, middle_y - 0.5 * x])
        if filled:
            places = Array.zeros((3, 2))
            places[:, 0] = across
            places[:, 1] = down
            ax.add_patch(plt.Polygon(places, color="k"))
        else:
            ax.plot(across[:2], down[:2], color="k")
    ax.set_xlim(0.0, 1.0)
    ax.set_ylim(0.0, 1.0)
    ax.savefig("corner.png")
    print(filled, middle_x, middle_y)


def main() -> Raises[None, OSError | ValueError]:
    for filled in [False, True]:
        for middle_x, middle_y in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]:
            draw(filled, middle_x, middle_y)
"#;

/// Lines and shapes that leave the axes through the pixel at any of their corners are drawn. At the
/// upper left one rounding could put an edge a hair left of the axes, in a column that is not
/// there, and the program stopped (roadmap 1.9.2154).
#[test]
fn lines_and_shapes_leave_the_axes_through_their_corners() {
    let directory = package("plotting-corners", &[("main.byn", CORNERS)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .current_dir(&directory)
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert_eq!(printed.lines().count(), 8, "{printed}");
}
