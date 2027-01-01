//! The four lines of the box of a plot, `ax.spines` of `byplot` (roadmap 3.15.51, decision 0046),
//! built and run. The places are matplotlib 3.11.2's.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::{Command, Output};

/// Builds and runs the `main` whose lines are `body`, as the package `name`. `frame(ax)` prints the
/// black lines that the SVG file of `ax` holds outside its data and its ticks, and its rectangles.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(name: &str, body: &str) -> io::Result<Output> {
    let program = format!(
        r#"import byplot as plt


def frame(ax: plt.Axes) -> Raises[None, OSError | ValueError]:
    ax.savefig("a.svg")
    ax.savefig("a.png")
    ax.savefig("a.pdf")
    with open("a.svg") as file:
        for line in file.read().split("\n"):
            if line.startswith("<rect") and "stroke=" in line:
                print("box", line[line.find("x="):line.find(" fill")])
            if line.startswith("<path") and "square" in line and "clip" not in line:
                path = line[line.find("d=") + 3:]
                ink = line[line.find("stroke="):line.find(" stroke-line")]
                print(path[:path.find("\"")], ink)


def main() -> Raises[None, OSError | ValueError]:
    x = Array([-4.0, 4.0])
    ax = plt.axes()
    ax.plot(x, Array([1.0, 100.0]))
{body}"#
    );
    let directory = package(name, &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Command::new(&executable).current_dir(&directory).output()
}

/// A box nobody changed stays one rectangle. A line that is hidden or has no color is not drawn,
/// and lines moved to a value, a part of the axes and a distance outside them, and one that ends
/// early, lie where matplotlib puts them, also on a logarithmic axis.
#[test]
fn lines_of_the_box_are_hidden_moved_and_cut() {
    let body = r#"    frame(ax)
    for side in ["top", "right"]:
        ax.spines[side].set_visible(False)
    ax.spines["bottom"].set_color("none")
    frame(ax)
    other = plt.axes()
    other.plot(x, Array([1.0, 100.0]))
    other.set_yscale("log")
    for side in ["left", "right", "bottom", "top"]:
        other.spines[side].set_linewidth(1.5)
    other.spines["left"].set_position("zero")
    other.spines["bottom"].set_position(("axes", 0.25))
    other.spines["right"].set_position(("outward", 12.0))
    other.spines["right"].set_color("r")
    other.spines["top"].set_bounds(-2.0, 3.0)
    frame(other)
"#;
    let ran = run("plotting-spines", body).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        r##"box x="57.600" y="41.472" width="357.120" height="266.112"
M57.600 307.584L57.600 41.472 stroke="#000000" stroke-width="0.8"
M236.160 307.584L236.160 41.472 stroke="#000000" stroke-width="1.5"
M426.720 307.584L426.720 41.472 stroke="#ff0000" stroke-width="1.5"
M57.600 241.056L414.720 241.056 stroke="#000000" stroke-width="1.5"
M154.996 41.472L357.905 41.472 stroke="#000000" stroke-width="1.5"
"##
    );
}

/// A word that is not a place stops the program with matplotlib's words, and a name that is not a
/// line of the box as a dictionary does.
#[test]
fn wrong_places_are_named() {
    let cases = [
        (
            "ax.spines[\"left\"].set_position((\"inward\", 3.0))",
            "position[0] should be one of 'outward', 'axes', or 'data'",
        ),
        (
            "ax.spines[\"left\"].set_position(\"middle\")",
            "position should be 'center', 'zero' or a pair",
        ),
        ("ax.spines[\"side\"].set_visible(False)", "side"),
    ];
    for (k, (line, message)) in cases.iter().enumerate() {
        let ran = run(
            &format!("plotting-spine-faults-{k}"),
            &format!("    {line}\n"),
        )
        .unwrap();
        let report = panic_report(&ran);
        assert!(report.contains(message), "{report}");
    }
}
