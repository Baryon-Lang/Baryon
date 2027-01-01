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

/// What matplotlib 3.11.2 makes of the scales in `classes_of_color_follow_matplotlib`.
const CLASSES: &str = include_str!("../fixtures/plotting/matplotlib_classes.txt");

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

/// The scales of color put values where matplotlib 3.11.2's do: `SymLogNorm` and `PowerNorm` also
/// past their ends, `TwoSlopeNorm` with the end that the data do not give; a value that is not
/// finite has no place. Their colorbars have matplotlib's ticks and names, also where all values
/// are one.
#[test]
fn scales_of_color_follow_matplotlib() -> io::Result<()> {
    let program = r#"
import byplot as plt


def places(ax: plt.Axes) -> str:
    return "[" + ", ".join([f"{part:.6f}" for part in ax.images[0].data.flatten()]) + "]"


def bar(ax: InOut[plt.Axes], ticks: Array[f64, 1] = Array.zeros(0)) -> Raises[None, OSError]:
    ax.colorbar(ticks=ticks)
    print([round(tick, 3) for tick in ax._colorbars[0].ticks])
    names = ax._colorbars[0].ticklabels.copy()
    print([name.replace("$\\mathdefault{", "").replace("}$", "") for name in names])


def main() -> Raises[None, OSError | ValueError]:
    values = Array([[VALUES, float("nan")]])
    ax = plt.axes()
    ax.imshow(values, norm=plt.SymLogNorm(0.03, 0.5, vmin=-50, vmax=50, base=10))
    print(places(ax))
    bar(ax)
    ax = plt.axes()
    ax.pcolormesh(values, norm=plt.PowerNorm(0.5, vmin=-1, vmax=50))
    print(places(ax))
    ax = plt.axes()
    ax.imshow(values[:, 1:10], norm=plt.TwoSlopeNorm(vcenter=-1))
    print(places(ax))

    x = Array([0.0, 1.0, 4.0])
    ax = plt.axes()
    ax.scatter(x, x, c=x, norm=plt.TwoSlopeNorm(-1))
    print(places(ax))
    ax = plt.axes()
    ax.scatter(x, x, c=x * 25.0, norm=plt.PowerNorm(0.5))
    bar(ax)
    ax = plt.axes()
    ax.scatter(x, x, c=x / 10.0 - 0.1, norm=plt.SymLogNorm(linthresh=0.5))
    bar(ax)
    ax = plt.axes()
    counts, xedges, yedges = ax.hist2d(x, x, 2, norm=plt.PowerNorm(0.5))
    bar(ax, Array([-1.0, 1.0, 2.0]))

    same = plt.axes()
    same.imshow(Array.fill((2, 2), 3.0), norm=plt.SymLogNorm(0.5))
    bar(same)
    same.savefig("plot.svg")
"#
    .replace(
        "VALUES",
        "-60.0, -50.0, -1.0, -0.03, -0.01, 0.0, 0.02, 0.03, 0.5, 50.0, 70.0",
    );
    let (ran, plot) = run("plot-norms-scales", &program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    assert_eq!(
        printed,
        include_str!("../fixtures/plotting/matplotlib_scales.txt")
    );
    assert!(
        !plot.contains(">0.2<"),
        "the colorbar shows parts, not values"
    );
    Ok(())
}

/// `BoundaryNorm` gives each class the color matplotlib 3.11.2 gives it, with and without classes
/// past the ends and with one class, `CenteredNorm` the same part of its scale, and the ticks of
/// their colorbars are where matplotlib's are. A value that is not a number stays clear.
#[test]
fn classes_of_color_follow_matplotlib() -> io::Result<()> {
    let program = r#"
import byplot as plt


def bar(ax: InOut[plt.Axes]) -> Raises[None, OSError]:
    ax.colorbar()
    classes = len(ax.images[0].levels) - 1
    height = f64(classes) if classes > 0 else 1.0
    print([round(tick / height, 3) for tick in ax._colorbars[0].ticks])
    names = ax._colorbars[0].ticklabels.copy()
    print([name.replace("$\mathdefault{", "").replace("}$", "") for name in names])


def classes(bounds: list[f64], ncolors: int, extend: str) -> Raises[None, OSError]:
    ax = plt.axes()
    ax.imshow(Array([VALUES]), norm=plt.BoundaryNorm(bounds, ncolors, extend=extend))
    shown = ax.images[0].copy()
    colors: list[str] = []
    for place in shown.data.flatten():
        row = int(place - shown.vmin)
        red, green = (int(shown.cmap.colors[row, 0]), int(shown.cmap.colors[row, 1]))
        colors.append(f"{red:02x}{green:02x}{int(shown.cmap.colors[row, 2]):02x}")
    print(" ".join(colors))
    bar(ax)


def centered(norm: plt.CenteredNorm) -> Raises[None, OSError]:
    ax = plt.axes()
    ax.imshow(Array([VALUES]), norm=norm)
    print("[" + ", ".join([f"{part:.6f}" for part in ax.images[0].data.flatten()]) + "]")
    bar(ax)


def main() -> Raises[None, OSError | ValueError]:
    classes([0, 4, 5, 7], 256, "neither")
    classes([0, 4, 5, 7], 256, "min")
    classes([0, 4, 5, 7], 256, "max")
    classes([0, 4, 5, 7], 200, "both")
    classes([0, 4, 5, 7], 3, "neither")
    classes([0, 7], 256, "neither")
    classes([0, 7], 256, "max")
    classes([f64(k) * 0.5 - 2.0 for k in range(13)], 256, "neither")
    classes([0, 2.5, 2.7, 3], 256, "min")
    classes([0, 1, 2, 3, 4], 256, "neither")
    centered(plt.CenteredNorm())
    centered(plt.CenteredNorm(5))
    centered(plt.CenteredNorm(1, 10))
    centered(plt.CenteredNorm(1, -10))

    ax = plt.axes()
    absent = Array([[float("nan"), 1.0], [float("inf"), 2.0]])
    ax.pcolormesh(absent, norm=plt.BoundaryNorm(Array([0.0, 1.5, 9.0]), 256))
    print(ax.images[0].data.flatten())
    ax = plt.axes()
    x = Array([1.0, 2.0])
    ax.scatter(x, x, c=x, norm=plt.BoundaryNorm([0, 1.5, 9], 256, extend="both"))
    ax.colorbar()
    ax.savefig("plot.svg")
"#
    .replace("VALUES", "[-2, 0, 0.5, 4, 4.5, 5, 6.9, 7, 30.0]");
    let (ran, plot) = run("plot-norms-classes", &program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
    let (same, rest) = printed.split_at(printed.len().min(CLASSES.len()));
    assert_eq!(same, CLASSES);
    assert_eq!(rest, "[nan 0.5 inf 1.5]\n");
    assert!(plot.contains(">1.5<"), "the boundary is missing: {plot}");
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
            "ends",
            "ax.imshow(Array.zeros((2, 2)), norm=plt.PowerNorm(0.5, vmin=2, vmax=1))",
            "vmin must be less or equal to vmax",
        ),
        (
            "power",
            "ax.imshow(Array.zeros((2, 2)), norm=plt.PowerNorm(0))",
            "gamma must be above 0, not 0.0",
        ),
        (
            "even",
            "ax.imshow(Array.zeros((2, 2)), norm=plt.SymLogNorm(linthresh=0))",
            "'linthresh' must be positive",
        ),
        (
            "base",
            "ax.imshow(Array.zeros((2, 2)), norm=plt.SymLogNorm(0.1, base=2))",
            "base=2 is not built: SymLogNorm goes by powers of 10",
        ),
        (
            "middle",
            "ax.imshow(Array.zeros((2, 2)), norm=plt.TwoSlopeNorm(vcenter=5, vmin=6))",
            "vmin, vcenter, and vmax must be in ascending order",
        ),
        (
            "bounds",
            "ax.imshow(Array.zeros((2, 2)), norm=plt.BoundaryNorm([1], 256))",
            "You must provide at least 2 boundaries (1 region), not 1",
        ),
        (
            "rising",
            "ax.imshow(Array.zeros((2, 2)), norm=plt.BoundaryNorm([1, 3, 2], 256))",
            "the boundaries of BoundaryNorm must rise",
        ),
        (
            "many",
            "ax.imshow(Array.zeros((2, 2)), norm=plt.BoundaryNorm([1, 2, 3], 2, extend=\"max\"))",
            "There are 3 color bins including extensions, but ncolors = 2;",
        ),
        (
            "extend",
            "ax.imshow(Array.zeros((2, 2)), norm=plt.BoundaryNorm([1, 2], 256, extend=\"all\"))",
            "extend must be 'neither', 'min', 'max' or 'both', not 'all'",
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
