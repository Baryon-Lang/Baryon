//! Slanted text and insets (roadmap 3.15.24 and 3.15.25, decision 0046), built and run: names of
//! ticks and text at any angle, and axes in a box inside others, draw as matplotlib 3.11's do.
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
fn slanted_text_and_insets_are_drawn_as_the_reference_file() {
    let program = include_str!("../fixtures/plotting/slanted.byn");
    let (ran, directory) = run("plotting-slanted", program).unwrap();
    assert_eq!(stderr(&ran), "");
    let stored = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plotting/slanted.svg");
    let drawn = fs::read_to_string(directory.join("plot.svg")).unwrap();
    assert!(
        drawn == fs::read_to_string(stored).unwrap(),
        "the plot is not the reference file"
    );
    let page = fs::read(directory.join("plot.pdf")).unwrap();
    assert!(well_formed(&page).is_some(), "plot.pdf is not a PDF file");
}

/// What matplotlib raises an error for panics with what is wrong.
#[test]
fn unknown_settings_panic() {
    let cases = [
        (
            "side",
            "ax.set_xticks([1.0], [\"a\"], rotation=45, ha=\"top\")",
            "'top' is not a horizontal alignment: use 'left', 'center' or 'right'",
        ),
        (
            "axis",
            "ax.tick_params(axis=\"z\", rotation=45)",
            "tick_params's axis must be 'x', 'y' or 'both'",
        ),
        (
            "bounds",
            "ax.inset_axes([0.5, 0.5, 0.4], plt.axes())",
            "inset_axes needs a left, a bottom, a width and a height, not [0.5, 0.5, 0.4]",
        ),
        (
            "zoom",
            "ax.indicate_inset_zoom()",
            "indicate_inset_zoom needs an inset: call inset_axes first",
        ),
    ];
    for (name, call, message) in cases {
        let program = format!(
            "import byplot as plt\n\n\ndef main():\n    ax = plt.axes()\n    \
             {call}\n"
        );
        let (ran, _directory) = run(&format!("plotting-slanted-{name}"), &program).unwrap();
        assert_eq!(ran.status.code(), Some(101), "{name}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
}
