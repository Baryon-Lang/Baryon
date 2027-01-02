//! Histograms of several sets of data, markers at some points and lines in steps (roadmap 3.15.77,
//! decision 0046), built and run: each is what matplotlib 3.11.2 draws.

use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// The heights and edges of histograms of several sets, side by side, piled and as outlines, and
/// the ranges shown, are matplotlib's.
#[test]
fn groups_are_counted_as_in_matplotlib() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/groups.byn");
    let directory = package("plot-groups", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/plotting/matplotlib_groups.txt")
    );
    Ok(())
}

/// The columns of a table are sets too: their heights and edges, with weights and between edges as
/// well, are matplotlib's, and so is the drawing, which the reference file holds.
#[test]
fn columns_of_a_table_are_sets() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/hist_columns.byn");
    let directory = package("plot-hist-columns", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/plotting/matplotlib_hist_columns.txt")
    );
    assert_eq!(
        fs::read_to_string(directory.join("hist_columns.svg"))?,
        include_str!("../fixtures/plotting/hist_columns.svg")
    );
    Ok(())
}

/// Draws bars of each place, and lines with markers, into pictures of their own.
const PICTURES: &str = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    x = Array([1.0, 2.0, 3.0])
    y = Array([1.0, 3.0, 2.0])
    ax = plt.axes()
    ax.step(x, y, "o-")
    ax.savefig("step.svg")
    ax = plt.axes()
    ax.plot(x, y, "s-", markevery=2, drawstyle="steps-post")
    ax.savefig("every.svg")
    ax = plt.axes()
    ax.hist([Array([0.0, 1.0]), Array([1.0, 1.0])], 2)
    for one in ax.artists:
        print(one.x, one.y, one.widths)
    ax = plt.axes()
    ax.hist([Array([0.0, 1.0]), Array([1.0, 1.0])], 2, stacked=True, orientation="horizontal")
    for one in ax.artists:
        print(one.x, one.y, one.widths)
"#;

/// The markers of a line in steps stand at its points alone, where 1.0.0 marked the corners of
/// `step` too, and `markevery` leaves some out; bars take their places in the bins.
#[test]
fn markers_and_bars_have_their_places() -> io::Result<()> {
    let directory = package("plot-group-places", &[("main.byn", PICTURES)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
[0.05 0.55] [0. 0.] [0.2 0.2 1.  1. ]
[0.25 0.75] [0. 0.] [0.2 0.2 0.  2. ]
[0. 0.] [0.  0.5] [1.  1.  0.5 0.5]
[1. 1.] [0.  0.5] [0.  2.  0.5 0.5]
"
    );
    for (name, line, markers) in [
        ("step.svg", "L73.833 53.568L236.160 53.568", 3),
        ("every.svg", "L236.160 295.488L236.160 53.568", 2),
    ] {
        let drawn = fs::read_to_string(directory.join(name))?;
        assert!(drawn.contains(line), "{name}: {drawn}");
        let marked = drawn.matches("<use href=\"#marker").count();
        assert_eq!(marked, markers, "{name}");
    }
    Ok(())
}

/// What matplotlib raises for panics, with words that say what to give.
#[test]
fn groups_refuse_what_matplotlib_refuses() -> io::Result<()> {
    let cases = [
        (
            "ax.hist([x.copy(), x.copy()], color=[\"r\"])",
            "hist needs a color for each of 2 sets, not 1",
        ),
        (
            "ax.hist([x.copy()], weights=[x.copy(), x.copy()])",
            "hist needs weights for each of 1 sets, not 2",
        ),
        (
            "ax.hist([x.copy()], histtype=\"bars\")",
            "'bars' is not a histtype: use 'bar', 'barstacked', 'step' or 'stepfilled'",
        ),
        (
            "ax.plot(x, x, \"o\", markevery=0)",
            "markevery (0) is not a number of points above 0",
        ),
        (
            "ax.plot(x, x, drawstyle=\"stairs\")",
            "'stairs' is not a drawstyle: use 'default', 'steps-pre', 'steps-mid' or 'steps-post'",
        ),
    ];
    let mut program = String::from(
        "import sys\n\nimport byplot as plt\n\n\n\
         def main() -> Raises[None, ValueError]:\n    ax = plt.axes()\n    \
         x = Array([0.0, 1.0, 2.0])\n    case = int(sys.argv[1])\n",
    );
    for (number, (call, _)) in cases.iter().enumerate() {
        program += "    if case == ";
        program += &number.to_string();
        program += ":\n        ";
        program += call;
        program += "\n";
    }
    let directory = package("plot-group-panics", &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (number, (call, report)) in cases.iter().enumerate() {
        let ran = Command::new(&executable).arg(number.to_string()).output()?;
        assert_eq!(ran.status.code(), Some(101), "{call}");
        let report = format!("panic: assertion failed: {report}");
        let given = panic_report(&ran);
        assert!(given.starts_with(&report), "{call}: {given}");
    }
    Ok(())
}
