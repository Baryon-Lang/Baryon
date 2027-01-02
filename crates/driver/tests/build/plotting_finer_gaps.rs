//! Small things that programs for matplotlib ask of a plot (roadmap 3.15.105, decision 0046), built
//! and run: the color behind axes, areas up to where two curves cross, error bars at some points,
//! and patterns over the parts of `pie` and `stackplot`.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// Draws each in a file of its own.
const PROGRAM: &str = r##"import byplot as plt
from math import sin


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 10.0, 15)
    y = Array([sin(one) for one in x])
    zero = Array.zeros(15)
    for meet in [False, True]:
        ax = plt.axes()
        ax.fill_between(x, y, zero, where=y > zero, interpolate=meet)
        ax.set_xlim(0.0, 10.0)
        ax.savefig("meet.svg" if meet else "gap.svg")
    ax = plt.axes(facecolor="#123456")
    ax.savefig("color.svg")
    ax.savefig("clear.svg", transparent=True)
    ax.axis("off")
    ax.savefig("off.svg")
    fig = plt.figure()
    fig.add_subplot(211, facecolor="#123456")
    fig.add_axes((0.1, 0.1, 0.2, 0.2), facecolor="none")
    fig.axes[1].set_facecolor("#abcdef")
    fig.savefig("figure.svg")
    noisy = True
    ax = plt.axes()
    ax.errorbar([0, 1, 2, 3, 4], [2.0, 3.0, 1.0, 4.0, 2.0], yerr=0.3, ecolor="#123456")
    ax.errorbar([0.0, 1.0], [5.0, 6.0], yerr=[0.1, 0.2], errorevery=2, ecolor="#abcdef")
    ax.errorbar(x, y, yerr=0.1 if noisy else 0.2, errorevery=4, ecolor="#fedcba", fmt="o")
    ax.savefig("errors.svg")
    ax = plt.axes()
    ax.pie([1.0, 2.0, 3.0], hatch=["//", ""], edgecolor="r")
    ax.savefig("pie.svg")
    ax = plt.axes()
    ax.stackplot(x, [y + 2.0, y + 3.0], hatch=["x", "o"])
    ax.savefig("stack.svg")
"##;

/// How many error bars the path in the color `color` of `drawing` has.
fn bars(drawing: &str, color: &str) -> usize {
    drawing
        .lines()
        .find(|line| line.contains(&format!("stroke=\"{color}\"")))
        .map_or(0, |line| line.matches('M').count())
}

/// The area reaches the crossing at x = 3.1446 that matplotlib 3.11.2 finds, and stops at the point
/// before it without `interpolate`; the box has its color but for clear paper and `axis("off")`;
/// the bars are those of every point, every second and every fourth; and patterns are taken in
/// turn.
#[test]
fn finer_gaps_are_drawn_as_matplotlib_draws_them() -> io::Result<()> {
    let directory = package("plot-finer-gaps", &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let text = |name: &str| fs::read_to_string(directory.join(name));

    // The axes begin at 57.6 points and give 35.712 to each unit of x.
    assert!(text("meet.svg")?.contains("L169.899 295.488"));
    assert!(!text("gap.svg")?.contains("L169.899"));

    let filled = "fill=\"#123456\"";
    assert!(text("color.svg")?.contains(filled));
    assert!(!text("clear.svg")?.contains(filled));
    assert!(!text("off.svg")?.contains(filled));
    let figure = text("figure.svg")?;
    assert!(
        figure.contains(filled) && figure.contains("fill=\"#abcdef\""),
        "{figure}"
    );

    let errors = text("errors.svg")?;
    assert_eq!(bars(&errors, "#123456"), 5);
    assert_eq!(bars(&errors, "#abcdef"), 1);
    assert_eq!(bars(&errors, "#fedcba"), 4);

    assert_eq!(text("pie.svg")?.matches("<pattern ").count(), 2);
    assert_eq!(text("stack.svg")?.matches("<pattern ").count(), 2);
    Ok(())
}
