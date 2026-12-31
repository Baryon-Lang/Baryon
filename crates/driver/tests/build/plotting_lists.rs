//! Plots of lists and of whole numbers (roadmap 3.15.15): each form draws what the same call with
//! arrays of `f64` draws, and `hist` between edges counts as `numpy.histogram` does.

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

/// Draws `given` and `same`, two calls on the axes `ax`, into two SVG files a pair, and checks
/// that the files are equal.
///
/// # Errors
///
/// Fails with what the program printed, or the call that draws another picture.
fn draw_the_same(name: &str, pairs: &[(&str, &str)]) -> Result<(), String> {
    let mut program = String::from(
        "import byplot as plt\n\n\ndef main() -> Raises[None, OSError | ValueError]:\n    \
         x = Array([1.0, 2.0, 4.0])\n    y = Array([10.0, 30.0, 20.0])\n    \
         years = Array([1, 2, 4])\n    counts = Array([10, 30, 20])\n    \
         ones = [1, 2, 4]\n    tens = [10, 30, 20]\n    halves = [1.0, 2.0, 4.0]\n",
    );
    for (index, (given, same)) in pairs.iter().enumerate() {
        for (call, file) in [(given, "given"), (same, "same")] {
            program.push_str("    ax = plt.axes()\n    ax.");
            program.push_str(call);
            program.push_str("\n    ax.savefig(\"");
            program.push_str(file);
            program.push_str(&index.to_string());
            program.push_str(".svg\")\n");
        }
    }
    let (ran, directory) = run(name, &program).map_err(|error| error.to_string())?;
    if !ran.status.success() {
        return Err(stderr(&ran));
    }
    for (index, (given, _)) in pairs.iter().enumerate() {
        let read = |file: &str| {
            fs::read_to_string(directory.join(format!("{file}{index}.svg")))
                .map_err(|error| error.to_string())
        };
        if read("given")? != read("same")? {
            return Err(format!("`{given}` draws another picture"));
        }
    }
    Ok(())
}

/// Lines and points of lists and whole numbers, and ticks at them.
#[test]
fn lines_and_points_take_lists_and_whole_numbers() {
    let pairs = [
        (
            "plot([1, 2, 4], [10, 30, 20], \"o--\", label=\"a\")",
            "plot(x, y, \"o--\", label=\"a\")",
        ),
        ("plot([10, 30, 20])", "plot(y)"),
        ("plot(years, y, color=\"red\")", "plot(x, y, color=\"red\")"),
        ("plot(x, counts, \"s\")", "plot(x, y, \"s\")"),
        ("plot(counts, alpha=0.5)", "plot(y, alpha=0.5)"),
        (
            "loglog([1, 2, 4], [10, 30, 20], \"o-\")",
            "loglog(x, y, \"o-\")",
        ),
        ("semilogx([1, 2, 4], [10, 30, 20])", "semilogx(x, y)"),
        ("semilogy([1, 2, 4], [10, 30, 20])", "semilogy(x, y)"),
        (
            "scatter([1, 2, 4], [10, 30, 20], s=9)",
            "scatter(x, y, s=9.0)",
        ),
        ("scatter(years, y, c=y)", "scatter(x, y, c=y)"),
        (
            "scatter(1, 10, color=\"red\")",
            "scatter(x[:1], y[:1], color=\"red\")",
        ),
        (
            "set_xticks([1, 2, 4], [\"a\", \"b\", \"c\"])",
            "set_xticks(x, [\"a\", \"b\", \"c\"])",
        ),
        ("set_xticks(years)", "set_xticks(x)"),
        ("set_yticks([10, 30, 20])", "set_yticks(y)"),
        ("set_yticks(counts)", "set_yticks(y)"),
    ];
    assert_eq!(draw_the_same("plotting-lists-lines", &pairs), Ok(()));
}

/// Lists of whole numbers held in variables, and whole numbers against whole numbers
/// (roadmap 3.15.31).
#[test]
fn held_lists_of_whole_numbers_are_drawn() {
    let names = "[\"a\", \"b\", \"c\"]";
    let (bar_names, same_names) = (format!("bar({names}, tens)"), format!("bar({names}, y)"));
    let (barh_names, same_level) = (format!("barh({names}, tens)"), format!("barh({names}, y)"));
    let pairs = [
        ("plot(ones, tens, \"o\")", "plot(x, y, \"o\")"),
        ("plot(ones, halves)", "plot(x, x)"),
        ("plot(halves, tens)", "plot(x, y)"),
        ("plot(tens)", "plot(y)"),
        ("plot(years, counts)", "plot(x, y)"),
        ("scatter(ones, tens)", "scatter(x, y)"),
        ("scatter(ones, halves)", "scatter(x, x)"),
        ("scatter(halves, tens)", "scatter(x, y)"),
        ("scatter(years, counts)", "scatter(x, y)"),
        ("scatter(x, counts)", "scatter(x, y)"),
        ("bar(ones, tens)", "bar(x, y)"),
        ("bar(ones, halves)", "bar(x, x)"),
        ("bar(years, counts)", "bar(x, y)"),
        (&bar_names, &same_names),
        (&barh_names, &same_level),
        ("hist(tens, bins=4)", "hist(y, bins=4)"),
        ("set_xticks(ones)", "set_xticks(x)"),
        ("set_yticks(tens)", "set_yticks(y)"),
    ];
    assert_eq!(draw_the_same("plotting-lists-held", &pairs), Ok(()));
}

/// Bars that start or end at their place, that are open, and that have error bars, and pictures
/// with colors of their own: each is drawn as the same made of other calls (roadmap 3.15.31).
#[test]
fn bars_and_pictures_are_drawn_as_other_calls_draw_them() {
    let gray = "imshow(Array([[0.0, 1.0], [1.0, 0.0]]), cmap=\"gray\")";
    let pairs = [
        ("bar(x, y, 0.5, align=\"edge\")", "bar(x + 0.25, y, 0.5)"),
        ("bar(x, y, -0.5, align=\"edge\")", "bar(x - 0.25, y, 0.5)"),
        (
            "bar(x, y, bottom=x, align=\"edge\")",
            "bar(x + 0.4, y, bottom=x)",
        ),
        (
            "bar(x, y, yerr=x)",
            "bar(x, y)\n    ax.vlines(x, y - x, y + x, \"k\")",
        ),
        (
            "bar(ones, tens, bottom=[1, 1, 1], yerr=[1, 2, 4], ecolor=\"red\")",
            "bar(x, y, bottom=Array.ones(3))\n    ax.vlines(x, y + 1.0 - x, y + 1.0 + x, \"red\")",
        ),
        (
            "imshow(Array([[[0.0, 0.0, 0.0], [1.0, 1.0, 1.0]], \
             [[1.0, 1.0, 1.0], [0.0, 0.0, 0.0]]]))",
            gray,
        ),
        (
            "imshow(Array([[[0.0, 0.0, 0.0, 1.0], [2.0, 1.5, 1.0, 9.0]], \
             [[1.0, 1.0, 1.0, 1.0], [-1.0, 0.0, -0.5, 1.0]]]))",
            gray,
        ),
        (
            "imshow(Array([[[0, 0, 0], [255, 255, 255]], \
             [[255, 255, 255], [0, 0, 0]]]).astype(u8))",
            gray,
        ),
        (
            "imshow(Array([[1.0, 2.0]]), interpolation=\"none\")",
            "imshow(Array([[1.0, 2.0]]))",
        ),
    ];
    assert_eq!(draw_the_same("plotting-bars-pictures", &pairs), Ok(()));
}

/// Bars, histograms and images of lists and whole numbers.
#[test]
fn bars_histograms_and_images_take_lists_and_whole_numbers() {
    let pairs = [
        (
            "bar([\"a\", \"b\", \"c\"], [10, 30, 20])",
            "bar([\"a\", \"b\", \"c\"], y)",
        ),
        (
            "bar([\"a\", \"b\", \"c\"], counts)",
            "bar([\"a\", \"b\", \"c\"], y)",
        ),
        (
            "bar([1, 2, 4], [10, 30, 20], width=0.5)",
            "bar(x, y, width=0.5)",
        ),
        ("bar(years, y, color=\"red\")", "bar(x, y, color=\"red\")"),
        ("hist(counts, bins=4)", "hist(y, bins=4)"),
        ("hist([10, 30, 20], density=True)", "hist(y, density=True)"),
        (
            "hist(y, bins=[0, 15, 40])",
            "hist(y, bins=Array([0.0, 15.0, 40.0]))",
        ),
        (
            "imshow(Array([[1, -1], [-1, 1]]), cmap=\"gray\")",
            "imshow(Array([[1.0, -1.0], [-1.0, 1.0]]), cmap=\"gray\")",
        ),
    ];
    assert_eq!(draw_the_same("plotting-lists-bars", &pairs), Ok(()));
}

/// `histogram` and `hist` between edges: what `numpy.histogram` 2.5.5 gives for uneven edges, for
/// an edge given twice, first and last, for elements outside and for NaN, with `density` too.
#[test]
fn a_histogram_between_edges_is_numpys() {
    let program = "\
import byplot as plt
from math import nan
from stats import histogram


def main() -> None:
    x = Array([0.5, 1.0, 2.0, 2.0, 3.5, 4.0, -1.0, 9.0, nan])
    print(histogram(x, Array([0.0, 1.0, 2.0, 4.0]))[0])
    print(histogram(x, Array([1.0, 1.0, 2.0]))[0], histogram(x, Array([1.0, 2.0, 2.0]))[0])
    ax = plt.axes()
    heights, edges = ax.hist(x, bins=[0, 1, 2, 4], density=True)
    print(heights, edges)
";
    let (ran, _) = run("plotting-histogram-edges", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[1 1 4]\n[0 3] [1 2]\n[0.16666667 0.16666667 0.33333333] [0. 1. 2. 4.]\n"
    );
}

/// Edges that fall, or a single edge, end the program with the reason.
#[test]
fn a_histogram_refuses_edges_that_fall() {
    for (name, edges, reason) in [
        (
            "fall",
            "1.0, 0.0",
            "`bins` must increase monotonically, when an array",
        ),
        ("one", "1.0", "histogram needs at least two edges"),
    ] {
        let program = format!(
            "from stats import histogram\n\n\ndef main() -> None:\n    \
             print(histogram(Array([1.0]), Array([{edges}]))[0])\n"
        );
        let (ran, _) = run(&format!("plotting-histogram-{name}"), &program).unwrap();
        assert!(stderr(&ran).contains(reason), "{}", stderr(&ran));
    }
}
