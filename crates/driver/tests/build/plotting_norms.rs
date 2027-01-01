//! Colors spread over logarithms or through a stretch, and markers with sizes and edges of their own
//! (roadmap 3.15.19, decision 0046), built and run: they draw as matplotlib 3.11's do.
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

/// Six plots drawn as the stored reference file: an image and a mesh with logarithmic colors and
/// colorbars, an image through a stretch whose colorbar has ticks at the data's values, and markers
/// of many sizes, with edges, open, without edges and colored by the logarithm of a value.
#[test]
fn norms_and_markers_are_drawn_as_the_reference_file() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/norms.byn");
    let (ran, plot) = run("plot-norms", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting/norms.svg");
    let expected = fs::read_to_string(stored)?;
    assert!(plot == expected, "the plot is not the reference file");
    Ok(())
}

/// `norm="log"` colors as the logarithms drawn plainly do, on `imshow`, `pcolormesh`, `hist2d` and
/// `scatter`; sizes that are all one draw what that one size does; and the ticks a program gives a
/// stretched image's colorbar are values of the data, those outside it left out.
#[test]
fn norms_and_sizes_follow_their_plain_forms() -> io::Result<()> {
    let program = r#"
import byplot as plt
from astrobaryon.visualization import SqrtStretch, imshow_norm
from byplot import Axes
from math import log10


def drawn(ax: Axes) -> Raises[str, OSError | ValueError]:
    ax.savefig("one.svg")
    with open("one.svg") as file:
        return file.read()


def filled(log: bool) -> Raises[str, OSError | ValueError]:
    z = Array([[1.0, 10.0], [100.0, 1000.0]])
    x = Array([1.0, 2.0, 2.0, 3.0])
    ax = plt.axes()
    if log:
        ax.imshow(z, norm="log", vmin=10)
        ax.pcolormesh(z, norm="log", vmax=100)
        ax.scatter(x, x, c=x, norm="log")
    else:
        ax.imshow(log10(z), vmin=1.0)
        ax.pcolormesh(log10(z), vmax=2.0)
        ax.scatter(x, x, c=log10(x))
    return drawn(ax)


def main() -> Raises[None, OSError | ValueError]:
    print(filled(True) == filled(False))

    x = Array([1.0, 2.0, 3.0])
    zero = plt.axes()
    zero.scatter(x, x, c=Array([0.0, 10.0, 100.0]), norm="log")
    absent = plt.axes()
    absent.scatter(x, x, c=Array([float("nan"), 10.0, 100.0]), norm="log")
    print(drawn(zero) == drawn(absent))

    x = Array([1.0, 2.0, 2.0, 3.0])
    ax = plt.axes()
    ax.hist2d(x, x, bins=2, norm="log")
    ax.colorbar(ticks=Array([1.0, 2.0]))
    print("<image" in drawn(ax))

    few = plt.axes()
    few.scatter([1, 2], [3, 4], [50, 50], edgecolors="k", label="a")
    few.legend()
    one = plt.axes()
    one.scatter([1, 2], [3, 4], 50, edgecolors="k", label="a")
    one.legend()
    print(drawn(few) == drawn(one))

    stretched = plt.axes()
    data = Array([[0.0, 100.0], [200.0, 400.0]])
    imshow_norm(data, stretched, stretch=SqrtStretch())
    stretched.colorbar(ticks=Array([-5.0, 100.0, 400.0]), ticklabels=["low", "half", "top"])
    text = drawn(stretched)
    print(">low<" in text, ">half<" in text, ">top<" in text)
    print(stretched._colorbars[0].ticks)

    ax = plt.axes()
    ax.scatter([1, 2], [3, 4], [50, 90], marker="D", facecolors="none", edgecolors="r")
    ax.scatter([1, 2], [3, 4], [50, 90], marker="x")
    ax.savefig("points.png")
    ax.savefig("points.pdf")
"#;
    let (ran, _plot) = run("plot-norms-forms", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert_eq!(
        printed,
        "True\nTrue\nTrue\nTrue\nFalse True True\n[0.5 1. ]\n"
    );
    Ok(())
}

/// A diamond with an edge is as large as one without, a square of side `sqrt(s)` on its corner, as
/// matplotlib draws both (issue #3968).
#[test]
fn a_diamond_with_an_edge_keeps_its_size() -> io::Result<()> {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.scatter([1.0], [1.0], 400.0, marker="D", facecolors="none", edgecolors="r")
    ax.savefig("plot.svg")
"#;
    let (ran, svg) = run("plot-norms-diamond", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let diamond = "M236.160 160.386L250.302 174.528L236.160 188.670L222.018 174.528";
    assert!(svg.contains(diamond), "{svg}");
    Ok(())
}

/// A finder chart rings a place on the sky without hiding it: `scatter_coord` draws an open marker
/// on the pixel the position falls on, over an image with logarithmic colors. The grid, which goes
/// under everything else when the plot is saved, once took the ring's place, and a step histogram's.
#[test]
fn a_finder_chart_rings_its_target() -> io::Result<()> {
    let program = r#"
import astrobaryon.units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.visualization.wcsaxes import WCSAxes
from astrobaryon.wcs import WCS


def main() -> Raises[None, OSError | ValueError]:
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    wcs.wcs.crval = Array([202.47, 47.2])
    wcs.wcs.crpix = Array([5.0, 5.0])
    wcs.wcs.cdelt = Array([-0.001, 0.001])
    target = SkyCoord(Array([202.47]) * u.deg, Array([47.2]) * u.deg)
    ax = WCSAxes(wcs)
    ax.imshow(Array.ones((9, 9)), norm="log", vmin=0.1, vmax=10)
    ax.scatter_coord(target, s=400, edgecolors="r", facecolors="none")
    print(ax.axes.artists[0].x, ax.axes.artists[0].y)
    ax.axes.hist([1, 2, 3], histtype="step", edgecolor="lime")
    ax.grid()
    ax.savefig("plot.svg")
"#;
    let (ran, plot) = run("plot-norms-finder", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert_eq!(printed, "[4.] [4.]\n");
    assert!(plot.contains("fill=\"none\" stroke=\"#ff0000\" stroke-width=\"1.0\""));
    assert!(!plot.contains("fill=\"#ff0000\""), "the ring is filled");
    assert!(
        plot.contains("stroke=\"#00ff00\""),
        "the histogram is missing"
    );
    Ok(())
}

/// What matplotlib raises `ValueError` for panics with what works.
#[test]
fn wrong_norms_and_sizes_panic() -> io::Result<()> {
    let cases = [
        (
            "norm",
            "ax.imshow(Array.zeros((2, 2)), norm=\"sqrt\")",
            "'sqrt' is not a norm: use 'linear' or 'log'",
        ),
        (
            "limits",
            "ax.imshow(Array.zeros((2, 2)), norm=\"log\", vmin=0)",
            "Invalid vmin or vmax: norm='log' needs limits above 0",
        ),
        (
            "sizes",
            "ax.scatter([1, 2], [1, 2], [1, 2, 3])",
            "s must be a scalar, or the same size as x and y",
        ),
        (
            "marker",
            "ax.scatter([1], [2], [3], marker=\"P\", edgecolors=\"k\")\n    ax.savefig(\"a.svg\")",
            "'P' is not a marker",
        ),
    ];
    for (name, body, message) in cases {
        let program = format!(
            "import byplot as plt\n\n\ndef main() -> Raises[None, OSError | ValueError]:\n    \
             ax = plt.axes()\n    {body}\n"
        );
        let (ran, _plot) = run(&format!("plot-norms-{name}"), &program)?;
        assert_eq!(ran.status.code(), Some(101), "{name}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
