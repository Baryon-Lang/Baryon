//! Color names and the size of a PNG (roadmap 3.15.10, decision 0046), built and run: every way
//! of naming a color gives the `#rrggbb` matplotlib 3.11's `to_hex` gives, and `savefig`'s `dpi`
//! sets how many pixels a PNG has.

use super::{Scratch, baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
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

/// Each name with the color matplotlib 3.11.2's `matplotlib.colors.to_hex` gives it: CSS names in
/// small letters and capitals, the letters, the cycle past its tenth color, `tab10` names,
/// hexadecimal of both lengths, and grays.
const NAMED: [(&str, &str); 24] = [
    ("red", "#ff0000"),
    ("darkgreen", "#006400"),
    ("CornflowerBlue", "#6495ed"),
    ("rebeccapurple", "#663399"),
    ("aliceblue", "#f0f8ff"),
    ("yellowgreen", "#9acd32"),
    ("grey", "#808080"),
    ("cyan", "#00ffff"),
    ("c", "#00bfbf"),
    ("r", "#ff0000"),
    ("g", "#008000"),
    ("k", "#000000"),
    ("C0", "#1f77b4"),
    ("C9", "#17becf"),
    ("C12", "#2ca02c"),
    ("tab:orange", "#ff7f0e"),
    ("TAB:RED", "#d62728"),
    ("#1F77B4", "#1f77b4"),
    ("#abc", "#aabbcc"),
    ("0", "#000000"),
    ("0.75", "#bfbfbf"),
    (".5", "#808080"),
    ("1", "#ffffff"),
    ("1.0", "#ffffff"),
];

/// A line drawn in each of `NAMED` is written to the SVG file in matplotlib's color, in the
/// order drawn.
#[test]
fn color_names_are_matplotlibs() {
    let names: Vec<String> = NAMED.iter().map(|(name, _)| format!("{name:?}")).collect();
    let program = format!(
        "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array([0.0, 1.0])
    ax = plt.axes()
    for name in [{}]:
        ax.plot(x, x, color=name)
    ax.savefig(\"names.svg\")
",
        names.join(", ")
    );
    let (ran, directory) = run("plotting-color-names", &program).unwrap();
    assert_eq!(stderr(&ran), "");
    let svg = fs::read_to_string(directory.join("names.svg")).unwrap();
    let drawn: Vec<&str> = svg
        .lines()
        .filter(|line| line.contains("clip-path") && line.contains("stroke-width=\"1.5\""))
        .filter_map(|line| line.split("stroke=\"").nth(1)?.split('"').next())
        .collect();
    let expected: Vec<&str> = NAMED.iter().map(|(_, color)| *color).collect();
    assert_eq!(drawn, expected);
}

/// Text that is almost a color panics with the whole list of what is one, where matplotlib
/// raises `ValueError`: here a gray above 1, a letter that is no hexadecimal digit, a wrong
/// length and a capital letter, which matplotlib does not take either.
#[test]
fn names_that_are_no_color_panic() {
    for (number, name) in ["1.5", "#12345g", "#12345", "R", "."].iter().enumerate() {
        let program = format!(
            "\
import byplot as plt


def main():
    ax = plt.axes()
    ax.text(0.0, 0.0, \"here\", color={name:?})
"
        );
        let (ran, _directory) = run(&format!("plotting-no-color-{number}"), &program).unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        assert!(
            panic_report(&ran).starts_with(&format!(
                "panic: assertion failed: '{name}' is not a color: use a name such as 'red', a \
                 letter of 'bgrcmykw', 'C0' to 'C9', 'tab:blue', '#rrggbb', or a gray such as \
                 '0.75'"
            )),
            "{}",
            panic_report(&ran)
        );
    }
}

/// The width and height of the PNG file `name` in `directory`, from its `IHDR` chunk.
///
/// # Errors
///
/// Fails when the file cannot be read.
fn size(directory: &Scratch, name: &str) -> io::Result<(u32, u32)> {
    let bytes = fs::read(directory.join(name))?;
    let number = |at: usize| {
        bytes[at..at + 4]
            .iter()
            .fold(0, |number, byte| 256 * number + u32::from(*byte))
    };
    Ok((number(16), number(20)))
}

/// `dpi` gives a PNG its dots an inch, on an axes and on a figure, 100 when it is left out, and
/// leaves an SVG file as it is.
#[test]
fn dpi_sets_the_size_of_a_png() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array([0.0, 1.0])
    ax = plt.axes()
    ax.plot(x, x)
    ax.savefig(\"usual.png\")
    ax.savefig(\"fine.png\", dpi=300)
    ax.savefig(\"usual.svg\")
    ax.savefig(\"fine.svg\", dpi=300)
    fig = plt.subplots(1, 2, figsize=(8.0, 3.0))
    fig.savefig(\"grid.png\", dpi=50.0)
";
    let (ran, directory) = run("plotting-dpi", program).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(size(&directory, "usual.png").unwrap(), (640, 480));
    assert_eq!(size(&directory, "fine.png").unwrap(), (1920, 1440));
    assert_eq!(size(&directory, "grid.png").unwrap(), (400, 150));
    let usual = fs::read(directory.join("usual.svg")).unwrap();
    assert_eq!(fs::read(directory.join("fine.svg")).unwrap(), usual);
}

/// A `dpi` that is not a positive number panics, where matplotlib raises `ValueError`.
#[test]
fn a_dpi_that_is_not_positive_panics() {
    let program = "\
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    plt.axes().savefig(\"none.png\", dpi=0)
";
    let (ran, _directory) = run("plotting-dpi-zero", program).unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert!(
        panic_report(&ran).starts_with("panic: assertion failed: dpi must be positive, not 0.0"),
        "{}",
        panic_report(&ran)
    );
}
