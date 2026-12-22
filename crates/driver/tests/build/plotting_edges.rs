//! Plots at the edges of their arguments (roadmap 1.9.1326 and 1.9.1330 to 1.9.1332), built and
//! run: `errorbar` with its default format, axes near the largest `f64`, text smaller than a
//! point and images with no cells draw, where they stopped the program or wrote a broken file.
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

    assert_eq!(bytes("negative.png"), bytes("one.png"));

    for shape in ["0-0", "3-0", "0-3"] {
        assert!(!svg(&format!("image-{shape}.svg")).contains("<image"));
        let page = bytes(&format!("image-{shape}.pdf"));
        assert!(!String::from_utf8_lossy(&page).contains("/Subtype /Image"));
    }
}
