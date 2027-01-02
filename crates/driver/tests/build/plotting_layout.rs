//! How plots are laid out (roadmap 3.15.14, decision 0046), built and run: axes that share a range,
//! rows and columns of different sizes, units of one length, hidden axes, steps, bands and lines,
//! and legends with a title and columns, each where matplotlib 3.11 puts it.
//!
//! `tests/fixtures/plotting/README.md` says how the places were recorded from matplotlib.

use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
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

/// The value of the attribute `name` of the SVG element `line`, or 0 without one.
fn attribute(line: &str, name: &str) -> f64 {
    line.split_once(&format!(" {name}=\""))
        .and_then(|(_, rest)| rest.split('"').next())
        .and_then(|value| value.parse().ok())
        .unwrap_or_default()
}

/// The frame of each axes in the picture `svg`, as its left, top, width and height, with the texts
/// written after it, its tick labels and its legend, with a space between.
fn frames(svg: &str) -> Vec<([f64; 4], String)> {
    let mut found: Vec<([f64; 4], String)> = Vec::new();
    for line in svg.lines() {
        if line.starts_with("<rect") && line.contains("fill=\"none\"") {
            let place = ["x", "y", "width", "height"].map(|name| attribute(line, name));
            found.push((place, String::new()));
        } else if let Some((_, words)) = line
            .starts_with("<text")
            .then(|| line.split_once('>'))
            .flatten()
            && let Some((_, texts)) = found.last_mut()
        {
            let word = words.trim_end_matches("</text>");
            texts.push(' ');
            texts.push_str(word);
        }
    }
    found
}

/// Three figures: a grid sharing both axes after `tight_layout`, a plot over its residuals, and
/// circles under `axis("equal")`, `set_aspect` and `axis("off")` in columns of two widths. Every
/// frame is where matplotlib puts it, to a third of a point, with its numbers and legend.
#[test]
fn layouts_are_matplotlibs() {
    let program = "\
from math import cos, pi, sin
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 10.0, 200)
    y = sin(x)
    tight = plt.subplots(2, 2, figsize=(10.0, 8.0), sharex=True, sharey=True)
    tight.axes[0].plot(x, y)
    tight.axes[1].plot(x, 2.0 * y, \",\")
    tight.axes[2].step(x[::10], y[::10], where=\"mid\", label=\"mid\")
    tight.axes[2].step(x[::10], y[::10], label=\"pre\")
    tight.axes[2].legend(title=\"where\", ncols=2)
    tight.axes[2].set_xlabel(\"t\")
    tight.axes[3].axvspan(1.0, 3.0, label=\"span\")
    tight.axes[3].hlines(Array([-1.0, 1.0]), 2.0, 8.0)
    tight.axes[3].vlines(Array([4.0, 6.0]), -1.5, 1.5)
    tight.axes[3].legend()
    tight.tight_layout()
    tight.savefig(\"tight.svg\")

    d = Array.linspace(0.0, 1.0, 11)
    ratios = plt.subplots(2, 1, sharex=True, height_ratios=[3, 1])
    ratios.axes[0].errorbar(d, d * d, 0.05, fmt=\"o\", markersize=4.0, label=\"data\")
    ratios.axes[0].plot(d, d * d, label=\"fit\")
    ratios.axes[0].bar(d, 0.1 * d, 0.02, label=\"bars\")
    ratios.axes[0].legend()
    ratios.axes[1].plot(d, d - d * d)
    ratios.axes[1].set_ylim(0.0, 0.3)
    ratios.savefig(\"ratios.svg\")

    turn = Array.linspace(0.0, 2.0 * pi, 100)
    scales = plt.subplots(2, 2, width_ratios=[1, 2])
    scales.axes[0].plot(cos(turn), sin(turn))
    scales.axes[0].axis(\"equal\")
    scales.axes[1].plot(cos(turn), sin(turn))
    scales.axes[1].set_aspect(\"equal\")
    scales.axes[2].plot(cos(turn), sin(turn))
    scales.axes[2].axis(\"off\")
    scales.axes[3].plot(3.0 * cos(turn), sin(turn))
    scales.axes[3].axis(\"equal\")
    scales.axes[3].fill_between(turn, sin(turn), 0.5)
    scales.savefig(\"scales.svg\")
";
    let (ran, directory) = run("plotting-layouts", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let recorded = include_str!("../fixtures/plotting/matplotlib_layouts.txt");
    let mut drawn = Vec::new();
    for name in ["tight", "ratios", "scales"] {
        let svg = fs::read_to_string(directory.join(format!("{name}.svg"))).unwrap();
        for (place, words) in frames(&svg) {
            // Neither the x label nor the legend's title is among the recorded texts.
            let words = words.replace(" t ", " ").replace(" where ", " ");
            drawn.push((name, place, words));
        }
    }
    let lines: Vec<&str> = recorded.lines().collect();
    assert_eq!(drawn.len(), lines.len() / 2);
    for ((name, place, words), pair) in drawn.iter().zip(lines.chunks(2)) {
        let mut parts = pair[0].split(' ');
        assert_eq!(parts.next(), Some(*name));
        for (at, expected) in place.iter().zip(parts) {
            let expected: f64 = expected.parse().unwrap();
            assert!(
                (at - expected).abs() < 0.34,
                "{name}: {place:?}, {}",
                pair[0]
            );
        }
        let mut words: Vec<&str> = words.split_whitespace().collect();
        let mut expected: Vec<&str> = pair[1].split_whitespace().collect();
        words.sort_unstable();
        expected.sort_unstable();
        assert_eq!(words, expected, "{name}");
    }
}

/// Each shorter form draws the same file as the longer one it stands for: a step as the line through
/// its corners, `fill_between` to a number as to an array of it, one line of `hlines` as a list of
/// one, axes sharing a range as axes with that range, and a legend named by a list as one named by
/// labels, with what `bar` drew last.
#[test]
fn each_form_draws_what_it_stands_for() {
    let program = "\
import byplot as plt


def same(a: plt.Axes, b: plt.Axes) -> Raises[bool, OSError | ValueError]:
    a.savefig(\"a.svg\")
    b.savefig(\"b.svg\")
    with open(\"a.svg\") as first:
        with open(\"b.svg\") as second:
            return first.read() == second.read()


def main() -> Raises[None, OSError | ValueError]:
    x = Array([0.0, 1.0, 3.0])
    y = Array([2.0, 5.0, 4.0])
    a = plt.axes()
    a.step(x, y, \"r--\")
    a.step(x, y, where=\"post\", linewidth=2.0)
    a.step(x, y, where=\"mid\", label=\"mid\")
    b = plt.axes()
    level = Array([2.0, 2.0, 5.0, 5.0, 5.0, 4.0, 4.0])
    b.plot(Array([0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 3.0]), level, \"r--\")
    b.plot(Array([0.0, 1.0, 1.0, 1.0, 3.0, 3.0, 3.0]), level, linewidth=2.0)
    b.plot(Array([0.0, 0.5, 0.5, 1.0, 2.0, 2.0, 3.0]), level, label=\"mid\")
    print(\"step\", same(a, b))

    a = plt.axes()
    a.fill_between(x, y, 1.0, alpha=0.5)
    a.hlines(3.0, 0.0, 2.0)
    a.vlines(1.0, 0.0, 2.0, \"k\", \":\")
    b = plt.axes()
    b.fill_between(x, y, Array.fill(3, 1.0), alpha=0.5)
    b.hlines(Array([3.0]), Array([0.0]), Array([2.0]))
    b.vlines(Array([1.0]), 0.0, 2.0, colors=\"k\", linestyles=\"dotted\")
    print(\"number\", same(a, b))

    a = plt.axes()
    a.bar(x, y)
    a.plot(x, y)
    a.legend([\"line\", \"bars\"])
    b = plt.axes()
    b.bar(x, y, label=\"bars\")
    b.plot(x, y, label=\"line\")
    b.legend()
    print(\"legend\", same(a, b))

    joined = plt.subplots(1, 2, sharex=True)
    apart = plt.subplots(1, 2)
    joined.axes[0].semilogy(x, y)
    joined.axes[1].plot(10.0 * x, y)
    joined.axes[1].set_xlim(30.0, 0.0)
    for k in range(2):
        apart.axes[k].set_xlim(30.0, 0.0)
    apart.axes[0].semilogy(x, y)
    apart.axes[1].plot(10.0 * x, y)
    joined.savefig(\"a.svg\")
    apart.savefig(\"b.svg\")
    with open(\"a.svg\") as first:
        with open(\"b.svg\") as second:
            print(\"shared\", first.read() == second.read())
";
    let (ran, _directory) = run("plotting-layout-forms", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "step True\nnumber True\nlegend True\nshared True\n"
    );
}

/// `axis("equal")` on linked axes widens the range that is not shared, so the link holds, with the
/// ticks matplotlib 3.11.2 shows; when both are shared it panics, where matplotlib raises
/// `RuntimeError`.
#[test]
fn units_of_one_length_keep_linked_axes_together() {
    let program = "\
import byplot as plt


def grid(sharex: bool, sharey: bool, equal: int, path: str) -> Raises[None, OSError | ValueError]:
    fig = plt.subplots(1, 2, sharex=sharex, sharey=sharey)
    fig.axes[0].plot(Array([0.0, 10.0]), Array([0.0, 5.0]))
    fig.axes[1].plot(Array([0.0, 4.0, 10.0]), Array([0.0, 50.0, 150.0]))
    fig.axes[equal].axis(\"equal\")
    fig.savefig(path)


def main() -> Raises[None, OSError | ValueError]:
    grid(True, False, 1, \"x-right.svg\")
    grid(False, True, 1, \"y-right.svg\")
    grid(True, False, 0, \"x-left.svg\")
    grid(False, True, 0, \"y-left.svg\")
    grid(True, True, 0, \"both.svg\")
";
    let (ran, directory) = run("plotting-linked-equal", program).unwrap();
    assert_eq!(ran.status.code(), Some(101));
    let reason = "axis('equal') and adjustable='datalim' are not allowed when both axes are shared";
    assert!(stderr(&ran).contains(reason), "{}", stderr(&ran));
    let (x, wide) = ("0.0 2.5 5.0 7.5 10.0", "−25 0 25 50");
    let (small, y) = ("0 1 2 3 4 5", "0 20 40 60 80 100 120 140");
    let cases = [
        (
            "x-right",
            [x, small],
            [x, "67.5 70.0 72.5 75.0 77.5 80.0 82.5"],
        ),
        ("y-right", [x, y], [wide, ""]),
        ("x-left", [x, "−5.0 −2.5 0.0 2.5 5.0 7.5 10.0"], [x, y]),
        ("y-left", [wide, y], [x, ""]),
    ];
    for (name, left, right) in cases {
        let svg = fs::read_to_string(directory.join(format!("{name}.svg"))).unwrap();
        let shown: Vec<String> = frames(&svg)
            .into_iter()
            .map(|(_, texts)| texts.trim().to_owned())
            .collect();
        let expected = [left, right].map(|both| both.join(" ").trim().to_owned());
        assert_eq!(shown, expected, "{name}");
    }
}

/// A grid whose ratios, a step whose place, an aspect, an option of `axis` or a number of columns
/// make no sense panics with what is wrong, where matplotlib raises `ValueError`.
#[test]
fn layouts_that_make_no_sense_panic() {
    let cases = [
        (
            "plotting-ratio-count",
            "plt.subplots(2, 1, height_ratios=[3, 1, 1])",
            "height_ratios needs one ratio for each of the 2 rows, not 3",
        ),
        (
            "plotting-ratio-sign",
            "plt.subplots(1, 2, sharey=True, width_ratios=[1, 0])",
            "width_ratios must be positive, not 0.0",
        ),
        (
            "plotting-step-place",
            "plt.axes().step(Array.zeros(2), Array.zeros(2), where=\"before\")",
            "'before' is not a place for a step: use 'pre', 'post' or 'mid'",
        ),
        (
            "plotting-aspect-name",
            "plt.axes().set_aspect(\"square\")",
            "'square' is not an aspect: use 'equal', 'auto' or a number",
        ),
        (
            "plotting-aspect-sign",
            "plt.axes().set_aspect(-1.0)",
            "aspect must be finite and positive, not -1.0",
        ),
        (
            "plotting-axis-option",
            "plt.axes().axis(\"none\")",
            "Unrecognized string 'none' to axis; try 'on', 'off', 'equal', 'scaled' or 'auto'",
        ),
        (
            "plotting-legend-columns",
            "plt.axes().legend(ncols=0)",
            "legend needs at least one column, not 0",
        ),
    ];
    for (name, call, message) in cases {
        let program = format!("import byplot as plt\n\n\ndef main():\n    {call}\n");
        let (ran, _directory) = run(name, &program).unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        assert!(stderr(&ran).contains(message), "{name}: {}", stderr(&ran));
    }
}

/// `sharex="col", sharey="row"` draws what giving each column one range along x and each row one
/// along y draws, with numbers along the outside alone, and the other way round keeps the numbers;
/// both were compared with matplotlib 3.11.2's pictures (roadmap 3.15.46).
#[test]
fn rows_and_columns_share_an_axis() {
    let program = r#"import byplot as plt


def draw(fig: InOut[plt.Figure]) -> None:
    for k in range(6):
        fig.axes[k].plot([1, k + 2], [1, 10 * (k + 1)])


def same(first: plt.Figure, second: plt.Figure) -> Raises[bool, OSError | ValueError]:
    first.savefig("a.svg")
    second.savefig("b.svg")
    with open("a.svg") as a:
        with open("b.svg") as b:
            return a.read() == b.read()


def main() -> Raises[None, OSError | ValueError]:
    shared = plt.subplots(2, 3, sharex="col", sharey="row")
    draw(shared)
    shared.axes[4].set_xlim(0, 9)
    shared.axes[2].set_yscale("log")
    apart = plt.subplots(2, 3)
    draw(apart)
    for k in range(6):
        ends = [5.2, 9.0, 7.3][k % 3]
        apart.axes[k].set_xlim([0.8, 0.0, 0.7][k % 3], ends)
        apart.axes[k].label_outer()
    for k in range(3):
        apart.axes[k].set_yscale("log")
        apart.axes[k].set_ylim(10.0 ** -0.07385606273598312, 10.0 ** 1.5509773174556458)
        apart.axes[3 + k].set_ylim(-1.95, 62.95)
    print(same(shared, apart))
    for which in [("all", "none"), ("none", "all")]:
        word = plt.subplots(2, 3, sharex=which[0], sharey=which[1])
        flag = plt.subplots(2, 3, sharex=which[0] == "all", sharey=which[1] == "all")
        draw(word)
        draw(flag)
        print(same(word, flag))
    crossed = plt.subplots(2, 3, sharex="row", sharey="col")
    draw(crossed)
    crossed.savefig("crossed.svg")
    one = plt.subplots(2, 3, sharex="row")
    other = plt.subplots(2, 3, sharex="row", sharey="none")
    print(same(one, other))
    one = plt.subplots(2, 3, sharey="row")
    other = plt.subplots(2, 3, sharex=False, sharey="row")
    print(same(one, other))
    plt.subplots(2, 3, sharex="column")
"#;
    let (ran, directory) = run("plotting-shared-rows", program).unwrap();
    let message = "'column' is not a valid value for sharex; supported values are 'all', 'row', \
                   'col', 'none'";
    assert!(stderr(&ran).contains(message), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "True\nTrue\nTrue\nTrue\nTrue\n"
    );
    // Every one of the six has its numbers: a 2 or a 20 stands under or beside each.
    let crossed = fs::read_to_string(directory.join("crossed.svg")).unwrap();
    assert!(crossed.matches(">2</text>").count() >= 3);
    assert!(crossed.matches(">20</text>").count() >= 4);
}

/// `set` draws what the methods it stands for draw, leaves alone what it is not given, and panics
/// on names without places (roadmap 3.15.45).
#[test]
fn several_settings_are_the_single_ones() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    one = plt.axes()
    one.plot([1, 2, 3], [1, 10, 100])
    one.set_title(\"kept\")
    one.set(xlabel=\"x\", ylabel=\"y\", xlim=(0, 4), ylim=(1, 200), yscale=\"log\")
    one.set(xticks=[1, 2, 3], xticklabels=[\"a\", \"b\", \"c\"])
    one.savefig(\"one.svg\")
    each = plt.axes()
    each.plot([1, 2, 3], [1, 10, 100])
    each.set_title(\"kept\")
    each.set_xlabel(\"x\")
    each.set_ylabel(\"y\")
    each.set_xlim(0, 4)
    each.set_ylim(1, 200)
    each.set_yscale(\"log\")
    each.set_xticks([1, 2, 3], [\"a\", \"b\", \"c\"])
    each.savefig(\"each.svg\")
    bare = plt.axes()
    bare.set(title=\"t\", xscale=\"log\", yticks=[], aspect=\"equal\")
    print(bare.title, bare.xlog, bare._aspect)
    bare.set(xticklabels=[\"a\"])
";
    let (ran, directory) = run("plotting-several-settings", program).unwrap();
    assert!(
        stderr(&ran).contains("set needs xticks beside xticklabels"),
        "{}",
        stderr(&ran)
    );
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "t True 1.0\n");
    let [one, each] =
        ["one.svg", "each.svg"].map(|name| fs::read_to_string(directory.join(name)).unwrap());
    assert!(
        one == each,
        "one call draws something else than single ones"
    );
}

/// A legend's box has corners round by a fifth of its letters' size, 2 points here, and lets a
/// fifth of what it covers through, as matplotlib 3.11.2 has both; `fancybox=False` leaves four
/// corners and `framealpha` is its opacity (roadmap 3.15.43).
#[test]
fn a_legends_box_is_round_or_square() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    for name, fancy, alpha in [(\"round\", True, 0.8), (\"square\", False, 1.0)]:
        ax = plt.axes()
        ax.plot([1, 2], [1, 2], label=\"a\")
        ax.legend(loc=\"upper left\", fancybox=fancy, framealpha=alpha)
        ax.savefig(name + \".svg\")
";
    let (ran, directory) = run("plotting-legend-box", program).unwrap();
    assert_eq!(stderr(&ran), "");
    for (name, points, opacity) in [("round", 36, Some("0.8")), ("square", 4, None)] {
        let svg = fs::read_to_string(directory.join(format!("{name}.svg"))).unwrap();
        let fill = svg
            .lines()
            .find(|line| line.starts_with("<path") && line.contains("fill=\"#ffffff\""))
            .unwrap();
        assert_eq!(fill.matches(['M', 'L']).count(), points, "{fill}");
        let shown = fill.split("fill-opacity=\"").nth(1);
        assert_eq!(shown.and_then(|rest| rest.split('"').next()), opacity);
    }
}

/// The examples of the page on layouts build, run and write their pictures.
#[test]
fn the_examples_of_the_page_run() {
    let page = include_str!("../../../../docs/reference/plot-layout.md");
    let pictures = [
        "fit.png",
        "tides.svg",
        "orbit-and-parts.svg",
        "decay.svg",
        "scatter-and-counts.svg",
        "waves.svg",
        "ticks.svg",
        "galaxy-types.svg",
        "noise.svg",
        "stars.svg",
        "confusion.svg",
        "visitors.svg",
        "units.svg",
        "exoplanets.svg",
        "sine.svg",
        "order.svg",
        "faint.svg",
        "orbit.png",
        "levels.svg",
        "photons.svg",
        "wavebands.svg",
        "spare-and-short.svg",
        "steps-of-data.svg",
        "filled-star.svg",
        "groups.svg",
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
