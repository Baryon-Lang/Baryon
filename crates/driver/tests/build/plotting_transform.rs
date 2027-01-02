//! Places given in parts of an axes or of a figure, `transform=` and `Figure.text` (roadmap
//! 3.15.99, decision 0046), built and run against a reference file that was laid beside
//! matplotlib's picture.

use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// Text, boxes, lines and bands at parts of the axes, on logarithmic axes and axes of dates too,
/// and text over the whole figure.
#[test]
fn places_in_parts_of_the_axes() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/transform.byn");
    let directory = package("plot-transform", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        fs::read_to_string(directory.join("transform.svg"))?,
        include_str!("../fixtures/plotting/transform.svg")
    );
    Ok(())
}

/// A date given as a part of the width panics.
#[test]
fn a_date_is_no_part_of_the_width() -> io::Result<()> {
    let program = "import byplot as plt\nfrom datetime import date\n\n\ndef main() -> Raises[None, ValueError]:\n    \
                   ax = plt.axes()\n    \
                   ax.text(date(2026, 1, 1), 0.5, \"new year\", transform=ax.transAxes)\n";
    let directory = package("plot-transform-date", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(ran.status.code(), Some(101));
    let report = panic_report(&ran);
    assert!(
        report.contains("a date is no part of the width: use get_xaxis_transform()"),
        "{report}"
    );
    Ok(())
}
