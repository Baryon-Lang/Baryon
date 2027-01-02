//! Values over a plane (roadmap 3.15.13, decision 0046), built and run: `byplot`'s `quiver` draws
//! the arrows matplotlib 3.11 draws, `pcolormesh` its cells, `contour` and `contourf` take grids and
//! a number of levels, and `colorbar` shows the bands of `contourf`.
//!
//! `tests/fixtures/plotting/README.md` says how the arrows were recorded from matplotlib.

use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name` and runs it in its directory, which it returns with what
/// the program printed and which is removed when it is dropped.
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

/// The closed outlines filled in the picture `svg`, each as its coordinates with a space between.
fn filled_outlines(svg: &str) -> Vec<String> {
    let mut outlines = Vec::new();
    for line in svg.lines().filter(|line| !line.contains("fill=\"none\"")) {
        let Some((_, rest)) = line.split_once("<path d=\"M") else {
            continue;
        };
        let path = rest.split('"').next().unwrap_or_default();
        for outline in path.split('M') {
            outlines.push(outline.trim_end_matches('Z').replace('L', " "));
        }
    }
    outlines
}

/// Six fields of arrows: matplotlib's defaults with a NaN arrow, vectors in the units of the axes
/// about their middles, tips at the points of 1-D axes with a scale in inches, arrows colored by
/// a value, lines without heads, and wide heads. Every corner of every arrow is where matplotlib
/// puts it, to a thousandth of a point.
#[test]
fn arrows_are_where_matplotlib_draws_them() {
    let program = "\
from math import hypot, nan
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-2.0, 2.0, 5)
    y = Array.linspace(-1.0, 1.0, 4)
    X, Y = Array.meshgrid(x, y)
    U = -Y
    V = X.copy()
    V[0, 0] = nan
    uv = plt.axes()
    uv.quiver(X, Y, U, V)
    uv.savefig(\"uv.svg\")
    xy = plt.axes()
    xy.quiver(
        X, Y, U, V, angles=\"xy\", scale_units=\"xy\", scale=2.0, pivot=\"middle\", width=0.01
    )
    xy.savefig(\"xy.svg\")
    tip = plt.axes()
    tip.quiver(x, y, U, V, angles=\"xy\", pivot=\"tip\", scale_units=\"inches\")
    tip.savefig(\"tip.svg\")
    values = plt.axes()
    values.quiver(X, Y, U, V, hypot(X, Y), scale=30.0, scale_units=\"height\")
    values.savefig(\"values.svg\")
    bare = plt.axes()
    bare.quiver(X, Y, U, V, headwidth=0, headlength=0, headaxislength=0, pivot=\"middle\")
    bare.savefig(\"bare.svg\")
    wide = plt.axes()
    wide.quiver(X, Y, U, V, headwidth=6, headlength=8, headaxislength=6, width=0.005)
    wide.savefig(\"wide.svg\")
";
    let (ran, directory) = run("plotting-arrows", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let recorded = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plotting/matplotlib_arrows.txt"
    ));
    let mut drawn = String::new();
    for name in ["uv", "xy", "tip", "values", "bare", "wide"] {
        let svg = fs::read_to_string(directory.join(format!("{name}.svg"))).unwrap();
        for outline in filled_outlines(&svg) {
            drawn.push_str(name);
            drawn.push(' ');
            drawn.push_str(&outline);
            drawn.push('\n');
        }
    }
    assert_eq!(drawn, fs::read_to_string(recorded).unwrap());
}

/// A key's arrow is as long as the field it is for draws that length, whichever unit the field's
/// scale is in, and stands with its label where matplotlib puts them, to a thousandth of a point.
/// `tight_layout` makes no room for it, and its label may have several lines.
#[test]
fn a_key_shows_how_long_a_unit_is() {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    X, Y = Array.meshgrid(Array.linspace(-2.0, 2.0, 5), Array.linspace(-1.0, 1.0, 4))
    ax = plt.axes()
    a = ax.quiver(X, Y, -Y, X)
    b = ax.quiver(X, Y, X, Y, scale=4, scale_units="inches", width=0.01, pivot="middle")
    c = ax.quiver(X, Y, X, Y, angles="xy", scale_units="xy", scale=5)
    ax.quiverkey(a, 0.9, 1.05, 2, "2 m/s", labelpos="E")
    ax.quiverkey(a, 0.2, 1.05, 1, "one", labelpos="W")
    ax.quiverkey(b, 0.75, 0.95, 3, "three", coordinates="figure", angle=30)
    ax.quiverkey(b, 1, 0.5, 2, "two", labelpos="S", coordinates="data", labelsep=0.2)
    ax.quiverkey(c, 1, 0.3, 1, "up", labelpos="E", coordinates="inches", angle=90)
    ax.savefig("keys.svg")
    fig = plt.subplots(1, 1)
    q = fig.axes[0].quiver(X, Y, X, Y)
    fig.tight_layout()
    fig.savefig("bare.svg")
    fig.axes[0].quiverkey(q, 0.5, 1.2, 1, "above\nthe plot", color="r", labelcolor="b")
    fig.tight_layout()
    fig.savefig("tight.png")
    fig.savefig("tight.pdf")
    fig.savefig("tight.svg")
"#;
    let (ran, directory) = run("plotting-keys", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let expected = include_str!("../fixtures/plotting/matplotlib_keys.txt");
    let svg = fs::read_to_string(directory.join("keys.svg")).unwrap();
    let outlines = filled_outlines(&svg);
    for line in expected.lines() {
        let numbers: Vec<&str> = line.splitn(18, ' ').collect();
        assert!(outlines.contains(&numbers[..16].join(" ")), "{line}");
        let label = format!(">{}<", numbers[17]);
        let written = svg.lines().find(|text| text.contains(&label)).unwrap();
        assert!(
            written.contains(&format!("x=\"{}\"", numbers[16])),
            "{written}"
        );
    }
    let tight = fs::read_to_string(directory.join("tight.svg")).unwrap();
    assert!(tight.contains(">above<") && tight.contains(">the plot<"));
    let bare = fs::read_to_string(directory.join("bare.svg")).unwrap();
    let moved = bare.lines().find(|line| !tight.contains(line));
    assert_eq!(moved, None, "the key has moved the plot");
}

/// The lines of the picture `svg` that hold an image.
fn images(svg: &str) -> Vec<&str> {
    svg.lines().filter(|line| line.contains("<image")).collect()
}

/// The cells of `pcolormesh` keep sharp edges when they are many one way and few the other, in even
/// and in uneven columns, and on a logarithmic axis they lie between their edges on that axis: rows
/// from 1 to 10, 100 and 1000 come out one height, as rows from 0 to 1, 2 and 3 do on an even one,
/// and a row that starts at 0 reaches down to the end of the axis.
#[test]
fn cells_are_sharp_and_follow_the_axis() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    wide = plt.axes()
    x = Array.linspace(0.0, 10.0, 1002)
    wide.pcolormesh(x, Array([0.0, 1.0, 2.0, 3.0]), x[:1001] * Array.ones((3, 1001)))
    wide.savefig(\"wide.svg\")
    uneven = plt.axes()
    cells = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    uneven.pcolormesh(Array([5.0, 3.0, 2.5, 0.0]), Array([2.0, 1.0, 0.0]), cells)
    uneven.savefig(\"uneven.svg\")
    even = plt.axes()
    even.pcolormesh(Array([0.0, 1.0, 2.0]), Array([0.0, 1.0, 2.0, 3.0]), cells.reshape((3, 2)))
    even.savefig(\"even.svg\")
    log = plt.axes()
    decades = Array([1.0, 10.0, 100.0, 1000.0])
    log.pcolormesh(Array([0.0, 1.0, 2.0]), decades, cells.reshape((3, 2)))
    log.set_yscale(\"log\")
    log.savefig(\"log.svg\")
    zero = plt.axes()
    four = Array([[1.0, 2.0], [3.0, 4.0]])
    zero.pcolormesh(Array([0.0, 1.0, 2.0]), Array([0.0, 10.0, 100.0]), four)
    zero.set_yscale(\"log\")
    zero.set_ylim(1.0, 100.0)
    zero.savefig(\"zero.svg\")
    halves = plt.axes()
    halves.pcolormesh(Array([0.0, 1.0, 2.0]), decades[:3], four)
    halves.set_yscale(\"log\")
    halves.savefig(\"halves.svg\")
";
    let (ran, directory) = run("plotting-mesh-cells", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let read = |name: &str| fs::read_to_string(directory.join(format!("{name}.svg"))).unwrap();
    for name in ["wide", "uneven", "log"] {
        let svg = read(name);
        assert!(images(&svg)[0].contains("image-rendering"), "{name}");
    }
    assert_eq!(images(&read("log")), images(&read("even")));
    let (zero, halves) = (read("zero"), read("halves"));
    let place = |svg: &str| images(svg)[0].split("href").next().map(str::to_owned);
    assert_eq!(place(&zero), place(&halves));
}

/// A colorbar shows the image, mesh or bands drawn last when it is asked for, whatever is drawn
/// after it.
#[test]
fn a_colorbar_keeps_its_image() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-1.0, 1.0, 9)
    X, Y = Array.meshgrid(x, x)
    Z = X * Y
    bands = plt.axes()
    bands.contourf(X, Y, Z)
    bands.colorbar()
    bands.savefig(\"bands.svg\")
    bands.imshow(100.0 * Z, cmap=\"gray\", aspect=\"auto\")
    bands.quiver(X, Y, X, Y, 100.0 * Z, cmap=\"plasma\")
    bands.savefig(\"bands-more.svg\")
    picture = plt.axes()
    picture.imshow(Z, cmap=\"gray\")
    picture.colorbar()
    picture.savefig(\"picture.svg\")
    picture.contourf(Z, alpha=0.3)
    picture.savefig(\"picture-more.svg\")
";
    let (ran, directory) = run("plotting-colorbar-image", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let after_frame = |name: &str| {
        let svg = fs::read_to_string(directory.join(format!("{name}.svg"))).unwrap();
        let bar = svg.rfind("<image").unwrap();
        svg[bar..].to_owned()
    };
    assert_eq!(after_frame("bands"), after_frame("bands-more"));
    assert_eq!(after_frame("picture"), after_frame("picture-more"));
}

/// Each way to call `contour`, `contourf` and `pcolormesh` draws the same file as the plain one it
/// stands for: a grid of `Array.meshgrid` as its 1-D axes, `Z` alone as whole numbers, a number of
/// levels as the levels matplotlib picks for it, cells by their middles as by their edges, and cells
/// of one size as an image over the same place.
#[test]
fn each_form_draws_what_it_stands_for() {
    let program = "\
from math import exp
import byplot as plt


def same(a: plt.Axes, b: plt.Axes) -> Raises[bool, OSError | ValueError]:
    a.savefig(\"a.svg\")
    b.savefig(\"b.svg\")
    with open(\"a.svg\") as first:
        with open(\"b.svg\") as second:
            return first.read() == second.read()


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(-2.0, 2.0, 24)
    y = Array.linspace(-1.5, 1.5, 18)
    X, Y = Array.meshgrid(x, y)
    Z = X * exp(-X * X - Y * Y)

    a = plt.axes()
    a.contourf(X, Y, Z, cmap=\"RdBu_r\")
    a.contour(X, Y, Z, colors=\"k\")
    b = plt.axes()
    b.contourf(x, y, Z, cmap=\"RdBu_r\")
    b.contour(x, y, Z, colors=\"k\")
    print(\"grid\", same(a, b))

    a = plt.axes()
    a.contourf(Z)
    a.contour(Z)
    b = plt.axes()
    columns = Array.arange(24).astype(f64)
    rows = Array.arange(18).astype(f64)
    b.contourf(columns, rows, Z)
    b.contour(columns, rows, Z)
    print(\"alone\", same(a, b))

    a = plt.axes()
    a.contourf(X, Y, Z, 3)
    a.contourf(x, y, Z, 3)
    a.contour(X, Y, Z, 12)
    a.contour(x, y, Z, 12)
    b = plt.axes()
    three = Array([-0.5, -0.25, 0.0, 0.25, 0.5])
    twelve = Array([
        -0.48, -0.39999999999999997, -0.31999999999999995, -0.24, -0.15999999999999998,
        -0.07999999999999996, 0.0, 0.08000000000000007, 0.16000000000000003, 0.24,
        0.32000000000000006, 0.4, 0.48,
    ])
    b.contourf(x, y, Z, three)
    b.contourf(x, y, Z, three)
    b.contour(x, y, Z, twelve)
    b.contour(x, y, Z, twelve)
    print(\"count\", same(a, b))

    a = plt.axes()
    a.pcolormesh(Array([0.5, 1.5, 2.5]), Array([1.0, 3.0]), Array([[1.0, 2.0, 3.0], [4.0, 5.0, 7.0]]))
    b = plt.axes()
    b.imshow(
        Array([[1.0, 2.0, 3.0], [4.0, 5.0, 7.0]]), origin=\"lower\", aspect=\"auto\",
        extent=(0.0, 3.0, 0.0, 4.0),
    )
    print(\"middles\", same(a, b))

    a = plt.axes()
    a.pcolormesh(Array([[1.0, 2.0], [4.0, 5.0]]))
    edges = Array([0.0, 1.0, 2.0])
    across, up = Array.meshgrid(edges, edges)
    b = plt.axes()
    b.pcolormesh(across, up, Array([[1.0, 2.0], [4.0, 5.0]]))
    print(\"edges\", same(a, b))

    a = plt.axes()
    a.pcolormesh(Array([7.0, 3.0, 1.0, 0.0]), Array([0.0, 1.0]), Array([[1.0, 2.0, 3.0]]))
    b = plt.axes()
    b.pcolormesh(Array([0.0, 1.0, 3.0, 7.0]), Array([0.0, 1.0]), Array([[3.0, 2.0, 1.0]]))
    print(\"falling\", same(a, b))
";
    let (ran, _directory) = run("plotting-field-forms", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "grid True\nalone True\ncount True\nmiddles True\nedges True\nfalling True\n"
    );
}

/// A colorbar after `contourf` shows its bands, with matplotlib's ticks: every second of twenty even
/// levels, from the one that keeps 0, and each of a few uneven ones, evenly apart.
#[test]
fn colorbars_show_the_bands_of_contourf() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    Z = Array([[-0.45, 0.45], [0.1, 0.3]])
    even = plt.axes()
    even.contourf(Z, levels=Array.linspace(-0.45, 0.45, 19))
    even.set_xticks(Array.zeros(0))
    even.set_yticks(Array.zeros(0))
    even.colorbar()
    even.savefig(\"even.svg\")
    uneven = plt.axes()
    uneven.contourf(Z, levels=Array([-0.5, -0.2, 0.0, 0.05, 0.4]))
    uneven.set_xticks(Array.zeros(0))
    uneven.set_yticks(Array.zeros(0))
    uneven.colorbar(label=\"V\")
    uneven.savefig(\"uneven.svg\")
";
    let (ran, directory) = run("plotting-field-colorbars", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let texts = |name: &str| {
        let svg = fs::read_to_string(directory.join(name)).unwrap();
        let mut found = Vec::new();
        for line in svg.lines().filter(|line| line.contains("<text")) {
            let text = line.split_once('>').map_or("", |(_, rest)| rest);
            found.push(text.trim_end_matches("</text>").to_owned());
        }
        found.join(" ")
    };
    assert_eq!(texts("even.svg"), "−0.4 −0.3 −0.2 −0.1 0.0 0.1 0.2 0.3 0.4");
    assert_eq!(texts("uneven.svg"), "−0.50 −0.20 0.00 0.05 0.40 V");
}

/// A mesh or a field of arrows that does not fit its points, and a word `quiver` does not know, each
/// panic with what is wrong, where matplotlib raises.
#[test]
fn wrong_fields_panic() {
    let cases = [
        (
            "plotting-mesh-sizes",
            "pcolormesh(Array.arange(4).astype(f64), Array.arange(2).astype(f64), \
             Array.zeros((2, 3)))",
            "pcolormesh needs an x and a y for each column and row of C, or for each edge: C is 2 \
             by 3, X has 4 and Y has 2",
        ),
        (
            "plotting-mesh-order",
            "pcolormesh(Array([0.0, 2.0, 1.0]), Array([0.0, 1.0]), Array.zeros((2, 3)))",
            "pcolormesh needs X and Y that rise, or fall, all the way",
        ),
        (
            "plotting-mesh-slanted",
            "pcolormesh(Array([[0.0, 1.0], [0.5, 1.5]]), Array([[0.0, 0.0], [1.0, 1.0]]), \
             Array.zeros((2, 3)))",
            "pcolormesh needs an X and a Y for each cell of C, or for each corner: C is 2 by 3, X \
             is 2 by 2 and Y is 2 by 2",
        ),
        (
            "plotting-arrow-sizes",
            "quiver(Array.zeros(2), Array.zeros(2), Array.zeros(3), Array.zeros(2))",
            "quiver needs a U and a V for each of its 2 points, found 3 and 2",
        ),
        (
            "plotting-arrow-pivot",
            "quiver(0.0, 0.0, 1.0, 1.0, pivot=\"head\")",
            "'head' is not a pivot: use 'tail', 'middle' or 'tip'",
        ),
        (
            "plotting-arrow-units",
            "quiver(0.0, 0.0, 1.0, 1.0, scale_units=\"cm\")",
            "'cm' is not a unit of scale: use 'width', 'height', 'dots', 'inches', 'x', 'y' or 'xy'",
        ),
        (
            "plotting-arrow-angles",
            "quiver(0.0, 0.0, 1.0, 1.0, angles=\"data\")",
            "'data' is not a direction: use 'uv' or 'xy'",
        ),
        (
            "plotting-key-of-others",
            "quiverkey(plt.axes().quiver(0.0, 0.0, 1.0, 1.0), 0, 1, 1, \"1\")",
            "Q is not a quiver of these axes",
        ),
        (
            "plotting-key-side",
            "set_xlim(0, 1)\n    ax = plt.axes()\n    q = ax.quiver(0.0, 0.0, 1.0, 1.0)\n    \
             ax.quiverkey(q, 0, 1, 1, \"1\", labelpos=\"top\")",
            "'top' is not a side for the label: use 'N', 'S', 'E' or 'W'",
        ),
        (
            "plotting-key-place",
            "set_xlim(0, 1)\n    ax = plt.axes()\n    q = ax.quiver(0.0, 0.0, 1.0, 1.0)\n    \
             ax.quiverkey(q, 0, 1, 1, \"1\", coordinates=\"page\")",
            "'page' is not a valid value for coordinates",
        ),
    ];
    for (name, call, message) in cases {
        let program = format!("import byplot as plt\n\n\ndef main():\n    plt.axes().{call}\n");
        let (ran, _directory) = run(name, &program).unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        assert!(stderr(&ran).contains(message), "{name}: {}", stderr(&ran));
    }
}

/// The examples of the page on plotting values over a plane build, run and write their pictures.
#[test]
fn the_examples_of_the_page_run() {
    let page = include_str!("../../../../docs/reference/plot-fields.md");
    let pictures = [
        "field.png",
        "significant.svg",
        "flow.svg",
        "depth.svg",
        "disk.png",
        "stars.png",
        "vectors.svg",
        "key.svg",
        "streams.png",
        "galaxy.png",
        "decades.png",
        "scales.png",
        "classes.png",
    ];
    let programs: Vec<&str> = page
        .split("```python\n")
        .skip(1)
        .filter_map(|rest| rest.split("```").next())
        .collect();
    assert_eq!(programs.len(), pictures.len());
    for (program, picture) in programs.iter().zip(pictures) {
        let (ran, directory) = run(&format!("plotting-page-{picture}"), program).unwrap();
        assert_eq!(stderr(&ran), "", "{picture}");
        assert!(directory.join(picture).exists(), "{picture}");
    }
}
