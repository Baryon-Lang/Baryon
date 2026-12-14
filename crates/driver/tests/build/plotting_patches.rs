//! Patches (roadmap 4.7.4, decision 0046), built and run: `byplot`'s `Circle`, `Ellipse`,
//! `Rectangle` and `Polygon` and `Axes.add_patch` draw as matplotlib 3.11's patches, with
//! matplotlib's default colors, filled or not.
//!
//! The reference file in `tests/fixtures/plotting` was written by this program and checked
//! against matplotlib's drawing of the same patches; its `README.md` says how.

use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// The directory of reference plots.
fn fixtures() -> &'static Path {
    Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plotting"
    ))
}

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

/// An unfilled red circle, a rectangle turned 30 degrees about its corner in the default blue
/// at half opacity, a green triangle and a black ellipse turned 45 degrees, 2 points wide,
/// drawn as the stored reference file, the axes following the patches with matplotlib's 5%
/// margin.
#[test]
fn patches_are_drawn_as_the_reference_file() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.add_patch(plt.Circle((0.0, 0.0), 1.0, fill=False, edgecolor=\"r\"))
    ax.add_patch(plt.Rectangle((1.0, 1.0), 2.0, 1.0, angle=30.0, alpha=0.5))
    corners = Array.zeros((3, 2))
    corners[1, 0] = -2.0
    corners[2, 1] = -2.0
    ax.add_patch(plt.Polygon(corners, color=\"tab:green\"))
    ax.add_patch(plt.Ellipse((2.0, -1.0), 2.0, 1.0, angle=45.0, fill=False, linewidth=2.0))
    ax.savefig(\"patches.svg\")
";
    let (ran, directory) = run("plotting-patches", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    let drawn = fs::read_to_string(directory.join("patches.svg")).unwrap();
    let reference = fs::read_to_string(fixtures().join("patches.svg")).unwrap();
    assert_eq!(
        drawn, reference,
        "patches.svg differs from the reference file"
    );
}

/// A patch in a color that is not a color panics, where matplotlib raises `ValueError`.
#[test]
fn a_patch_in_no_color_panics() {
    let program = "\
import byplot as plt


def main():
    plt.axes().add_patch(plt.Circle((0.0, 0.0), 1.0, color=\"white\"))
";
    let (ran, _directory) = run("plotting-patch-color", program).unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert!(
        panic_report(&ran).starts_with("panic: assertion failed: False, f\"{c!r} is not a color"),
        "{}",
        panic_report(&ran)
    );
}
