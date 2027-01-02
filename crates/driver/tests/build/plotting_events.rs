//! Marks at moments (roadmap 3.15.82, decision 0046), built and run: the ranges of `eventplot` are
//! matplotlib 3.11.2's, and its drawing the reference file that was laid beside matplotlib's.

use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// One row, rows drawn alike and each in its own way, upright and lying, from arrays, a table and a
/// list, with an empty row among them.
#[test]
fn moments_are_marked_as_matplotlib_marks_them() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/events.byn");
    let directory = package("plot-events", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/plotting/matplotlib_events.txt")
    );
    assert_eq!(
        fs::read_to_string(directory.join("events.svg"))?,
        include_str!("../fixtures/plotting/events.svg")
    );
    Ok(())
}

/// What matplotlib raises `ValueError` for panics with what is wrong.
#[test]
fn rows_without_a_value_each_panic() -> io::Result<()> {
    let cases = [
        (
            "[1.0, 2.0], orientation=\"upright\"",
            "'upright' is not an orientation: use 'horizontal' or 'vertical'",
        ),
        (
            "[Array([1.0]), Array([2.0])], colors=[\"k\"]",
            "eventplot takes a value of colors for each row: there are 1 for 2 rows",
        ),
    ];
    for (k, (arguments, message)) in cases.iter().enumerate() {
        let program = format!(
            "import byplot as plt\n\n\ndef main():\n    plt.axes().eventplot({arguments})\n"
        );
        let directory = package(&format!("plot-events-{k}"), &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert_eq!(ran.status.code(), Some(101), "{arguments}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
    Ok(())
}
