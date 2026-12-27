//! Labels on contour lines and bands past the last level (roadmap 3.15.26 and 3.15.27, decision
//! 0046), built and run: `clabel` and `contourf`'s `extend` draw as matplotlib 3.11's do.
//!
//! The reference file in `tests/fixtures/plotting` was written by this program and checked
//! against matplotlib's drawing of the same figures; its `README.md` says how.

use super::plotting_pdf::well_formed;
use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds `program` as the package `name` and runs it there; returns what it printed and the
/// folder it ran in.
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

/// Three plots drawn as the stored reference file, and as a PDF page a reader can open.
#[test]
fn labels_on_contours_are_drawn_as_the_reference_file() {
    let program = include_str!("../fixtures/plotting/clabel.byn");
    let (ran, directory) = run("plotting-clabel", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting/clabel.svg");
    let drawn = fs::read_to_string(directory.join("plot.svg")).unwrap();
    assert!(
        drawn == fs::read_to_string(stored).unwrap(),
        "the plot is not the reference file"
    );
    let page = fs::read(directory.join("plot.pdf")).unwrap();
    assert!(well_formed(&page).is_some(), "plot.pdf is not a PDF file");
}

/// A contour line runs with the higher values on its left, lines with two ends come first, and a
/// closed one starts at the right edge of its first cell, so labels and dashes fall where
/// matplotlib puts them: the points of a small grid, as contourpy 1.4.0 lists them.
#[test]
fn contour_lines_run_as_matplotlibs_do() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    Z = Array([
        [0.0, 0.0, 0.0, 0.0, 2.0],
        [0.0, 2.0, 0.0, 0.0, 2.0],
        [0.0, 0.0, 0.0, 0.0, 0.0],
    ])
    ax.contour(Z, levels=[1.0])
    ax.set_xlim(0.0, 4.0)
    ax.set_ylim(0.0, 2.0)
    for x, y in zip(ax.artists[0].x, ax.artists[0].y):
        print(x, y)
";
    let (ran, _directory) = run("plotting-clabel-lines", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "4.0 1.5\n3.5 1.0\n3.5 0.0\nnan nan\n\
         1.0 0.5\n1.5 1.0\n1.0 1.5\n0.5 1.0\n1.0 0.5\nnan nan\n"
    );
}

/// What matplotlib raises an error for panics with what is wrong.
#[test]
fn unknown_settings_panic() {
    let cases = [
        (
            "level",
            "ax.clabel(ax.contour(Z, levels=[1.0]), [2.0])",
            "Specified levels [2.] don't match available levels [1.]",
        ),
        (
            "format",
            "ax.clabel(ax.contour(Z, levels=[1.0]), fmt=\"level\")",
            "clabel's fmt: ",
        ),
        (
            "other",
            "plt.axes().clabel(ax.contour(Z, levels=[1.0]))",
            "clabel needs what contour returned on the same axes",
        ),
        (
            "extend",
            "ax.contourf(Z, extend=\"up\")",
            "extend must be 'neither', 'both', 'min' or 'max', not 'up'",
        ),
    ];
    for (name, call, message) in cases {
        let program = format!(
            "import byplot as plt\n\n\ndef main():\n    ax = plt.axes()\n    \
             Z = Array([[0.0, 1.0], [1.0, 2.0]])\n    {call}\n"
        );
        let (ran, _directory) = run(&format!("plotting-clabel-{name}"), &program).unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
}
