//! One end of a range set alone, margins, and histograms over a range of their own (roadmap
//! 3.15.73, decision 0046), built and run: the ranges shown and the counts are matplotlib 3.11.2's.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::{Command, Output};

/// Builds `program` as the package `name`, runs it there, and returns what it printed.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, program: &str) -> io::Result<Output> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Command::new(&executable).current_dir(&directory).output()
}

/// Eighteen plots show the ranges matplotlib shows: with one end given before and after more is
/// drawn, on axes turned round and logarithmic ones, with margins above and below 0, beside bars
/// and images, whose edges hold, and for histograms with `range` and `log`.
#[test]
fn ranges_follow_matplotlib() -> io::Result<()> {
    let ran = run(
        "plot-margins",
        include_str!("../fixtures/plotting/margins.byn"),
    )?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/plotting/matplotlib_margins.txt")
    );
    Ok(())
}

/// Axes that share an axis show the margin of the first of them, as in matplotlib. Where one of
/// them fixes one end, the other end still holds the data of them all, and ends that two of them
/// fix count together. Each figure is the same file as one with the ranges matplotlib shows.
#[test]
fn shared_axes_keep_the_data_of_all() -> io::Result<()> {
    let program = r#"
import byplot as plt


def panels() -> plt.Figure:
    fig = plt.subplots(2, 1, sharex=True, sharey=True)
    fig.axes[0].plot(Array([0.0, 10.0]), Array([1.0, 2.0]))
    fig.axes[1].plot(Array([5.0, 40.0]), Array([3.0, 9.0]))
    return fig


def same(one: plt.Figure, other: plt.Figure) -> Raises[bool, OSError | ValueError]:
    one.savefig("one.svg")
    other.savefig("other.svg")
    with open("one.svg") as first:
        with open("other.svg") as second:
            return first.read() == second.read()


def main() -> Raises[None, OSError | ValueError]:
    parts = panels()
    parts.axes[0].set_ylim(bottom=0)
    parts.axes[1].set_xlim(left=2)
    parts.axes[0].set_xlim(right=30)
    whole = panels()
    whole.axes[0].set_xlim(2, 30)
    whole.axes[0].set_ylim(0, 9.4)
    print(same(parts, whole))
    for k in range(2):
        parts = panels()
        parts.axes[k].margins(x=0)
        whole = panels()
        whole.axes[0].set_xlim(0, 40)
        print(same(parts, whole))
"#;
    let ran = run("plot-margins-shared", program)?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "True\nTrue\nFalse\n");
    Ok(())
}

/// A limit that is not a number and a margin of half the range or more off each side stop the
/// program, where matplotlib raises `ValueError`.
#[test]
fn wrong_limits_and_margins_panic() -> io::Result<()> {
    let cases = [
        (
            "plot-margins-nan",
            "set_ylim(top=0.0 / 0.0)",
            "panic: assertion failed: Axis limits cannot be NaN or Inf",
        ),
        (
            "plot-margins-half",
            "margins(x=-0.5)",
            "panic: assertion failed: margin must be greater than -0.5",
        ),
    ];
    for (name, call, report) in cases {
        let program = format!("import byplot as plt\n\n\ndef main():\n    plt.axes().{call}\n");
        let ran = run(name, &program)?;
        assert_eq!(ran.status.code(), Some(101), "{name}");
        assert!(
            panic_report(&ran).starts_with(report),
            "{}",
            panic_report(&ran)
        );
    }
    Ok(())
}
