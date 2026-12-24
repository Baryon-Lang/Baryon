//! Ten plots of the kinds matplotlib's beginner tutorials draw (roadmap 3.15.11, decision 0046),
//! built and run: each program in `tests/fixtures/plotting/tutorial` draws the SVG file stored
//! beside it, which was compared with matplotlib 3.11.2's drawing of the same data. They cover
//! the short forms a newcomer writes first: `"r--"`, `plot(y)`, names given as x, `axis`,
//! `suptitle`, `loglog`, `axhline`, one number as an error, and `alpha`.

use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name`, runs it there, and returns what it printed and the
/// package's directory, which is removed when it is dropped.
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

/// Runs the program `name` of the `tutorial` directory and compares the SVG file it writes with
/// the one stored beside it.
///
/// # Errors
///
/// Fails when a file cannot be read or written, or the program cannot be run.
fn draws_its_reference(name: &str) -> io::Result<()> {
    let tutorial = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plotting/tutorial"
    ));
    let program = fs::read_to_string(tutorial.join(format!("{name}.byn")))?;
    let (ran, directory) = run(&format!("plotting-tutorial-{name}"), &program)?;
    assert_eq!(stderr(&ran), "");
    let file = format!("{name}.svg");
    assert_eq!(
        fs::read_to_string(directory.join(&file))?,
        fs::read_to_string(tutorial.join(&file))?,
        "{name}"
    );
    Ok(())
}

/// Lines, points and formats: three labelled curves in a small figure, `plot(y)` and red
/// circles under `axis`, and `"r--"`, `"bs"`, `"g^"` and `"-.C1o"` named by `legend(labels)`.
#[test]
fn lines_and_formats_are_drawn_as_the_reference_files() {
    for name in ["simple", "points", "formats"] {
        draws_its_reference(name).unwrap();
    }
}

/// Grids of plots under one title: two in a column, and bars, markers and a line over names.
#[test]
fn grids_and_categories_are_drawn_as_the_reference_files() {
    for name in ["two", "categories"] {
        draws_its_reference(name).unwrap();
    }
}

/// A density histogram at 75% opacity under a title of two lines, and markers and a line that
/// show what is under them, with their legend.
#[test]
fn faint_bars_and_markers_are_drawn_as_the_reference_files() {
    for name in ["histogram", "scatter"] {
        draws_its_reference(name).unwrap();
    }
}

/// Logarithmic axes by `semilogx`, `semilogy` and `loglog`, with lines across and up the axes;
/// error bars of one length in a color of their own; and images with colorbars.
#[test]
fn scales_errors_and_images_are_drawn_as_the_reference_files() {
    for name in ["scales", "errors", "image"] {
        draws_its_reference(name).unwrap();
    }
}

/// `plot`'s short form names a line style, a marker and a color in any order, as matplotlib
/// 3.11.2's `_process_plot_format` reads each: an argument given by name wins, a marker alone
/// draws no line, and `"o"` with a line style draws both. A name used again as x keeps its place,
/// and `hist`'s densities are `NumPy`'s.
#[test]
fn short_forms_and_repeated_names_mean_what_matplotlib_means() {
    let program = "\
import byplot as plt


def main():
    x = Array([0.0, 1.0, 2.0, 4.0])
    ax = plt.axes()
    for fmt in [\"\", \"r\", \"o\", \"--\", \"ro\", \"o-\", \":Dg\", \"-.C12x\", \"red\", \"0.5\", \"|k\", \"k_-\"]:
        ax.plot(x, x, fmt)
        line = ax.artists[len(ax.artists) - 1].copy()
        print(f\"{fmt!r}\", line.color, f\"{line.marker!r}\", line.linewidth, len(line.dashes))
    ax.plot(x, x, \"r--o\", color=\"b\", linestyle=\"-\", marker=\"s\")
    last = ax.artists[len(ax.artists) - 1].copy()
    print(last.color, last.marker, last.linewidth, len(last.dashes))
    named = plt.axes()
    named.bar([\"b\", \"a\"], Array([1.0, 2.0]))
    named.plot([\"a\", \"c\", \"b\"], Array([1.0, 2.0, 3.0]))
    print(named.artists[1].x, named.categories)
    heights, edges = named.hist(x, 2, density=True)
    print(heights, edges)
";
    let (ran, _directory) = run("plotting-short-forms", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
'' #1f77b4 '' 1.5 0
'r' #ff0000 '' 1.5 0
'o' #ff7f0e 'o' 0.0 0
'--' #2ca02c '' 1.5 2
'ro' #ff0000 'o' 0.0 0
'o-' #d62728 'o' 1.5 0
':Dg' #008000 'D' 1.5 2
'-.C12x' #2ca02c 'x' 1.5 4
'red' #ff0000 '' 1.5 0
'0.5' #808080 '' 1.5 0
'|k' #000000 '|' 0.0 0
'k_-' #000000 '_' 1.5 0
#0000ff s 1.5 0
[1. 2. 0.] ['b', 'a', 'c']
[0.25 0.25] [0. 2. 4.]
"
    );
}

/// A line across the axes widens the range it lies along and not the other, as matplotlib's
/// `axhline` does, and `axis` fixes both ranges.
#[test]
fn a_line_across_the_axes_moves_one_range() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot(Array([10.0, 20.0]), Array([0.0, 1.0]))
    ax.axhline(5.0, color=\"red\")
    ax.savefig(\"free.svg\")
    ax.axis((0, 40, -10, 10))
    ax.savefig(\"fixed.svg\")
";
    let (ran, directory) = run("plotting-lines-across", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let labels = |file: &str| -> Vec<String> {
        let svg = fs::read_to_string(directory.join(file)).unwrap();
        svg.lines()
            .filter(|line| line.starts_with("<text"))
            .filter_map(|line| Some(line.split('>').nth(1)?.split('<').next()?.to_owned()))
            .collect()
    };
    let free = [
        "10", "12", "14", "16", "18", "20", "0", "1", "2", "3", "4", "5",
    ];
    assert_eq!(labels("free.svg"), free);
    let across = ["0", "5", "10", "15", "20", "25", "30", "35", "40"];
    let up = [
        "\u{2212}10.0",
        "\u{2212}7.5",
        "\u{2212}5.0",
        "\u{2212}2.5",
        "0.0",
        "2.5",
        "5.0",
        "7.5",
        "10.0",
    ];
    assert_eq!(labels("fixed.svg"), [&across[..], &up[..]].concat());
}

/// A format with a letter that is nothing, or with two colors, and an opacity past 1, each panic
/// at the call, where matplotlib raises `ValueError`.
#[test]
fn wrong_short_forms_and_opacities_panic() {
    let cases = [
        (
            "letter",
            "ax.plot(x, x, \"rz\")",
            "panic: assertion failed: 'rz' is not a valid format string (unrecognized character \
             'z'): use a color letter, a marker and a line style, such as 'ro', 'b--' or 'o-'",
        ),
        (
            "colors",
            "ax.plot(x, x, \"rb-\")",
            "panic: assertion failed: 'rb-' is not a valid format string (two line styles, \
             markers or colors)",
        ),
        (
            "opacity",
            "ax.scatter(x, x, alpha=1.5)",
            "panic: assertion failed: alpha (1.5) is outside 0-1 range",
        ),
    ];
    for (name, call, report) in cases {
        let program = format!(
            "import byplot as plt\n\n\ndef main():\n    x = Array([0.0, 1.0])\n    ax = plt.axes()\n    \
             {call}\n"
        );
        let (ran, _directory) = run(&format!("plotting-wrong-{name}"), &program).unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        assert!(
            panic_report(&ran).starts_with(report),
            "{}",
            panic_report(&ran)
        );
    }
}
