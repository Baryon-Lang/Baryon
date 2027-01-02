//! Ticks, numbers and labels along the top and the right of an axes (roadmap 3.15.98, decision
//! 0046), built and run against a reference file that was laid beside matplotlib's picture.

use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// Moved ticks and labels under a title, numbers on both edges, an axis that is hidden and a
/// logarithmic one whose ticks were moved and then styled.
#[test]
fn axes_stand_on_the_other_edges() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/sides.byn");
    let directory = package("plot-sides", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        fs::read_to_string(directory.join("sides.svg"))?,
        include_str!("../fixtures/plotting/sides.svg")
    );
    Ok(())
}

/// An edge that the axis has not panics, where matplotlib raises `ValueError`.
#[test]
fn edges_of_the_other_axis_panic() -> io::Result<()> {
    let cases = [
        (
            "ax.yaxis.tick_top()",
            "takes 'left' or 'right' here, not 'top'",
        ),
        (
            "ax.xaxis.set_ticks_position(\"both\")",
            "takes 'bottom' or 'top' here, not 'both'",
        ),
        (
            "ax.xaxis.set_label_position(\"left\")",
            "set_label_position takes 'bottom' or 'top'",
        ),
    ];
    for (k, (call, message)) in cases.iter().enumerate() {
        let program =
            format!("import byplot as plt\n\n\ndef main():\n    ax = plt.axes()\n    {call}\n");
        let directory = package(&format!("plot-sides-{k}"), &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert_eq!(ran.status.code(), Some(101), "{call}");
        let report = panic_report(&ran);
        assert!(report.contains(message), "{call}: {report}");
    }
    Ok(())
}
