//! Plots colored by values (roadmap 4.2.19.22, decision 0046), built and run: `scatter` with
//! `c=`, its colorbar and legend, and `hist2d`, with the colors, limits and counts that
//! matplotlib 3.11.2 and `NumPy` 2.5.5 give for the same calls.

use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::{Command, Output};

/// Builds the program whose `main` is `body`, with `x` and `y` the coordinates of five points,
/// as the package `name`, runs it in the package's directory, and returns what it printed and
/// the directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, body: &str) -> io::Result<(Output, Scratch)> {
    let program = format!(
        "\
import byplot as plt
from math import inf, nan
from stats import histogram2d
from zlib import decompress


def main() -> Raises[None, OSError | ValueError]:
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y = Array([1.0, 3.0, 2.0, 5.0, 4.0])
{body}"
    );
    let directory = package(name, &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    Ok((ran, directory))
}

/// The fill of each marker that has a color of its own in the SVG file `svg`, in the order drawn,
/// each checked to be its edge's color too.
fn fills(svg: &str) -> Vec<&str> {
    svg.split("<use ")
        .skip(1)
        .filter_map(|element| {
            let element = element.split("/>").next()?;
            let fill = element.split("fill=\"").nth(1)?.split('"').next()?;
            assert!(
                element.ends_with(&format!("stroke=\"{fill}\"")),
                "{element}"
            );
            Some(fill)
        })
        .collect()
}

/// `scatter` with `c=` gives each marker matplotlib's color of its value. A value that is NaN or
/// infinite drops its point, and the value of a point with no place does not stretch the
/// limits; `vmin`, `vmax` and `cmap` work as `imshow`'s do.
#[test]
fn scatter_colors_each_marker_by_its_value() {
    let (ran, directory) = run(
        "plotting-scatter-values",
        "    cases = [
        Array([0.0, 1.0, 2.0, 3.0, 10.0]), Array([nan, 1.0, 2.0, inf, 3.0]), Array.fill(5, 7.0),
    ]
    for k in range(len(cases)):
        ax = plt.axes()
        ax.scatter(x, y, c=cases[k])
        ax.savefig(f\"{k}.svg\")
    ax = plt.axes()
    ax.scatter(Array([0.0, 1.0, nan, 3.0, 4.0]), y, c=Array([0.0, 1.0, 20.0, 3.0, 10.0]))
    ax.savefig(\"3.svg\")
    ax = plt.axes()
    ax.scatter(x, y, c=cases[0], cmap=\"plasma\", vmin=1.0, vmax=3.0, alpha=0.5)
    ax.savefig(\"4.svg\")
",
    )
    .unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    let expected: [&[&str]; 5] = [
        &["#440154", "#482475", "#414487", "#355f8d", "#fde725"],
        &["#440154", "#21918c", "#fde725"],
        &["#440154"; 5],
        &["#440154", "#482475", "#355f8d", "#fde725"],
        &["#0d0887", "#0d0887", "#cc4778", "#f0f921", "#f0f921"],
    ];
    for (k, colors) in expected.iter().enumerate() {
        let svg = fs::read_to_string(directory.join(format!("{k}.svg"))).unwrap();
        assert_eq!(fills(&svg), *colors, "case {k}");
    }
}

/// Reads the page's drawing operators, the first stream of `values.pdf`, back with `zlib` into
/// `page.txt`, as the lines of `run`'s `main` after the figure is saved.
const PAGE: &str = "    data = Array.fromfile(\"values.pdf\", u8)
    at = 0
    while not (data[at] == u8(115) and data[at + 1] == u8(116) and data[at + 5] == u8(109)):
        at += 1  # the \"s\", \"t\" and \"m\" of \"stream\"
    end = at
    while not (data[end] == u8(101) and data[end + 1] == u8(110) and data[end + 3] == u8(115)):
        end += 1  # the \"e\", \"n\" and \"s\" of \"endstream\"
    decompress(data[at + 7:end - 1].copy()).tofile(\"page.txt\")
";

/// A PDF file sets each marker's own color, to fill it and to draw its edge, before the marker.
#[test]
fn a_pdf_gives_each_marker_its_own_color() {
    let body = format!(
        "    ax = plt.axes()
    ax.scatter(x, y, c=Array([0.0, 1.0, 2.0, 3.0, 10.0]))
    ax.savefig(\"values.pdf\")
{PAGE}"
    );
    let (ran, directory) = run("plotting-scatter-pdf", &body).unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    let page = fs::read_to_string(directory.join("page.txt")).unwrap();
    let mut rest = page.as_str();
    for color in [
        "0.267 0.004 0.329",
        "0.282 0.141 0.459",
        "0.255 0.267 0.529",
        "0.208 0.373 0.553",
        "0.992 0.906 0.145",
    ] {
        let set = format!("{color} rg {color} RG q 1 0 0 1 ");
        let at = rest.find(&set);
        assert!(at.is_some(), "{color} is not set before the next marker");
        rest = &rest[at.unwrap_or(0) + set.len()..];
    }
}

/// A PNG of markers colored by equal values is the PNG of markers in that one color, byte for
/// byte, for markers of the usual size and for one larger than the figure.
#[test]
fn a_png_of_equal_values_is_that_of_one_color() {
    let (ran, directory) = run(
        "plotting-scatter-png",
        "    for s in [36.0, 1e7]:
        name = \"small\" if s < 100.0 else \"large\"
        ax = plt.axes()
        ax.scatter(x, y, s, c=Array.fill(5, 7.0))
        ax.savefig(name + \"-values.png\")
        plain = plt.axes()
        plain.scatter(x, y, s, color=\"#440154\")
        plain.savefig(name + \"-color.png\")
",
    )
    .unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    for size in ["small", "large"] {
        let values = fs::read(directory.join(format!("{size}-values.png"))).unwrap();
        let color = fs::read(directory.join(format!("{size}-color.png"))).unwrap();
        assert!(values == color, "the {size} markers differ");
    }
}

/// `colorbar` shows the values of the last `scatter` with `c=`. For equal values it widens the
/// range, so every marker, and the legend's sample, takes the middle color, as matplotlib's do.
/// Values do not take a color from the cycle, so the next markers are the first blue.
#[test]
fn a_colorbar_and_a_legend_show_a_scatter() {
    let (ran, directory) = run(
        "plotting-scatter-colorbar",
        "    ax = plt.axes()
    ax.scatter(x, y, c=Array.fill(5, 7.0), label=\"seven\")
    ax.scatter(x, y + 1.0)
    ax.colorbar(label=\"speed\")
    ax.legend()
    ax.savefig(\"equal.svg\")
",
    )
    .unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    let svg = fs::read_to_string(directory.join("equal.svg")).unwrap();
    assert_eq!(fills(&svg), ["#21918c"; 5]);
    let shared: Vec<&str> = svg
        .split("<defs><path ")
        .skip(1)
        .filter_map(|path| {
            path.split("/>")
                .next()?
                .split("fill=\"")
                .nth(1)?
                .split('"')
                .next()
        })
        .filter(|fill| fill.starts_with('#'))
        .collect();
    assert_eq!(
        shared,
        ["#1f77b4", "#21918c"],
        "the second markers, then the legend"
    );
    for tick in ["6.4", "7.0", "7.6", "speed"] {
        assert!(
            svg.contains(&format!(">{tick}</text>")),
            "{tick} is missing"
        );
    }
}

/// `scatter` stops with matplotlib's words when `c` is not one value a point, and when both `c`
/// and `color` are given.
#[test]
fn scatter_refuses_values_it_cannot_use() {
    let cases = [
        (
            "plotting-scatter-length",
            "c=Array([1.0])",
            "'c' argument has 1 elements, which is inconsistent with 'x' and 'y' with size 5.",
        ),
        (
            "plotting-scatter-both",
            "c=y, color=\"r\"",
            "Supply a 'c' argument or a 'color' argument but not both",
        ),
    ];
    for (name, arguments, message) in cases {
        let body = format!("    ax = plt.axes()\n    ax.scatter(x, y, {arguments})\n");
        let (ran, _directory) = run(name, &body).unwrap();
        assert_eq!(ran.status.code(), Some(101));
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
}

/// `histogram2d` counts points on the edges as `NumPy` does, and `hist2d` returns the same,
/// draws the counts with x across, and fits the axes to the grid with no margin.
#[test]
fn hist2d_draws_what_histogram2d_counts() {
    let (ran, directory) = run(
        "plotting-hist2d",
        "    h, xedges, yedges = histogram2d(x, y, (2, 4))
    print(h, xedges, yedges)
    ax = plt.axes()
    counts, across, up = ax.hist2d(x, y, bins=(2, 4))
    print((counts == h).all(), (across == xedges).all(), (up == yedges).all())
    print(ax.xlim, ax.ylim)
    ax.colorbar()
    ax.savefig(\"counts.svg\")
    tens, _, _ = ax.hist2d(x, y)
    print(tens.shape, tens.sum(), tens[2, 5], tens[9, 7])
",
    )
    .unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8(ran.stdout).unwrap(),
        "\
[[1. 0. 1. 0.]
 [0. 1. 0. 2.]] [0. 2. 4.] [1. 2. 3. 4. 5.]
True True True
(0.0, 4.0) (1.0, 5.0)
(10, 10) 5.0 1.0 1.0
"
    );
    let svg = fs::read_to_string(directory.join("counts.svg")).unwrap();
    assert_eq!(
        svg.matches("<image ").count(),
        2,
        "the counts and the colorbar"
    );
}

/// `histogram2d` stops on arrays of two lengths.
#[test]
fn histogram2d_needs_as_many_x_as_y() {
    let body = "    h, _, _ = histogram2d(x, Array([1.0]))\n    print(h)\n";
    let (ran, _directory) = run("plotting-histogram2d-length", body).unwrap();
    assert_eq!(ran.status.code(), Some(101));
    let report = panic_report(&ran);
    assert!(
        report.contains("histogram2d needs x and y of the same length"),
        "{report}"
    );
}

/// The points of every line, grid lines included, that the SVG file `svg` draws inside the axes,
/// in the order drawn.
fn paths(svg: &str) -> Vec<&str> {
    svg.lines()
        .filter(|line| line.contains("clip-path") && line.contains("stroke-linejoin=\"round\""))
        .filter_map(|line| line.strip_prefix("<path d=\"")?.split('"').next())
        .collect()
}

/// `invert_yaxis` and `invert_xaxis` turn a range around whether it follows the data, was fixed
/// before or comes from an image, and `grid` takes the axis and the style of its lines. The points
/// and styles are those of matplotlib 3.11.2 for the same calls.
#[test]
fn axes_turn_around_and_grids_take_a_style() {
    let (ran, directory) = run(
        "plotting-turned-axes",
        "    ax = plt.axes()
    ax.invert_yaxis()
    ax.plot(x, y)
    ax.set_yticks(Array([2.0, 4.0]))
    ax.grid(True, axis=\"y\", color=\"red\", linestyle=\"--\", alpha=0.4)
    ax.savefig(\"data.svg\")
    ax = plt.axes()
    ax.set_ylim(0.0, 6.0)
    ax.invert_yaxis()
    ax.invert_xaxis()
    ax.plot(x, y)
    ax.grid()
    ax.grid(False)
    ax.savefig(\"fixed.svg\")
    ax = plt.axes()
    ax.invert_xaxis()
    ax.imshow(Array([[1.0, 2.0], [3.0, 4.0]]))
    ax.invert_yaxis()
    ax.plot(Array([0.0, 1.0]), Array([0.0, 1.0]))
    ax.savefig(\"image.svg\")
    ax = plt.axes()
    ax.plot(x, y)
    top = plt.axes()
    top.plot(x, y)
    top.invert_yaxis()
    ax.twiny(top)
    ax.savefig(\"twins.svg\")
    ax = plt.axes()
    ax.invert_yaxis()
    ax.invert_yaxis()
    ax.plot(x, y)
    ax.savefig(\"twice.svg\")
    ax.grid(axis=\"up\")
",
    )
    .expect("the plots are drawn");
    assert_eq!(ran.status.code(), Some(101), "{}", stderr(&ran));
    let read = |name: &str| fs::read_to_string(directory.join(name)).expect("it is written");
    let turned = "M73.833 53.568L154.996 174.528L236.160 114.048L317.324 295.488L398.487 235.008";
    let usual = "M73.833 295.488L154.996 174.528L236.160 235.008L317.324 53.568L398.487 114.048";
    let data = read("data.svg");
    let across = [
        "M57.600 114.048L414.720 114.048",
        "M57.600 235.008L414.720 235.008",
    ];
    assert_eq!(paths(&data), [across[0], across[1], turned]);
    let style = "stroke=\"#ff0000\" stroke-width=\"0.8\" stroke-linecap=\"butt\" \
                 stroke-linejoin=\"round\" stroke-dasharray=\"2.960,1.280\" stroke-opacity=\"0.4\"";
    assert_eq!(data.matches(style).count(), 2);
    assert_eq!(
        paths(&read("fixed.svg")),
        ["M398.487 85.824L317.324 174.528L236.160 130.176L154.996 263.232L73.833 218.880"]
    );
    assert_eq!(
        paths(&read("image.svg")),
        ["M169.632 241.056L302.688 108.000"]
    );
    assert_eq!(paths(&read("twins.svg")), [turned, turned]);
    assert_eq!(paths(&read("twice.svg")), [usual]);
    let report = panic_report(&ran);
    assert!(
        report.contains("grid's axis must be 'x', 'y' or 'both'"),
        "{report}"
    );
}
