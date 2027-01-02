//! Small things that matplotlib's gallery asks of a plot (roadmap 3.15.102, decision 0046), built
//! and run: lines past the edge, see-through text, the colormap `binary` and `\\binom`.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// Draws each in a file of its own.
const PROGRAM: &str = r##"import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot(0.0, 1.0, "^k", clip_on=False)
    ax.plot([0.0, 1.0], [0.0, 1.0], "r-")
    ax.set_xlim(0.0, 1.0)
    ax.set_ylim(0.0, 1.0)
    ax.savefig("edge.svg")
    for end in ["svg", "png", "pdf"]:
        for faint in [False, True]:
            ax = plt.axes()
            ax.text(0.5, 0.5, "draft $x^2$", color="r", alpha=0.4 if faint else 1.0)
            ax.annotate("plain", (0.2, 0.2), alpha=0.4 if faint else 1.0)
            ax.savefig(("faint." if faint else "full.") + end)
    for name in ["binary", "gray_r"]:
        ax = plt.axes()
        ax.imshow(Array.linspace(0.0, 1.0, 256).reshape((16, 16)), cmap=name)
        ax.savefig(name + ".png")
    ax = plt.axes()
    ax.text(0.0, 0.0, r"$\binom{n_i}{k^2} p^k$", fontsize=100.0)
    ax.savefig("binomial.svg")
"##;

/// The x and y of the letter `letter` of `drawing` at the font size `size`.
fn place(drawing: &str, letter: &str, size: &str) -> Option<(f64, f64)> {
    let element = drawing.split("<tspan ").find(|element| {
        element.contains(&format!(">{letter}<")) && element.contains(&format!("\"{size}\""))
    })?;
    let mut values = element.split('"');
    Some((values.nth(1)?.parse().ok()?, values.nth(1)?.parse().ok()?))
}

/// A marker on the edge is not cut, a see-through text says so in an SVG and a PDF file and is
/// lighter in a PNG file, `binary` is `gray_r`, as in matplotlib, and the letters of a binomial
/// stand as far from each other as matplotlib 3.11.2 puts them, to half a point at size 100.
#[test]
fn small_gaps_are_drawn_as_matplotlib_draws_them() -> io::Result<()> {
    let directory = package("plot-gaps", &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let text = |name: &str| fs::read_to_string(directory.join(name));
    let bytes = |name: &str| fs::read(directory.join(name));

    let edge = text("edge.svg")?;
    let marker = edge
        .lines()
        .find(|line| line.contains("fill=\"#000000\" stroke"));
    assert!(marker.is_some_and(|line| !line.contains("clip")), "{edge}");
    assert!(edge.contains("clip-path"), "the red line is still cut");

    assert_eq!(
        text("faint.svg")?.matches("fill-opacity=\"0.400\"").count(),
        2
    );
    assert!(!text("full.svg")?.contains("fill-opacity"));
    let pdf = |name: &str| bytes(name).map(|file| String::from_utf8_lossy(&file).into_owned());
    assert!(pdf("faint.pdf")?.contains("/ca 0.4"));
    assert!(!pdf("full.pdf")?.contains("/ca 0.4"));
    assert_ne!(bytes("faint.png")?, bytes("full.png")?);
    assert_eq!(bytes("binary.png")?, bytes("gray_r.png")?);

    let drawing = text("binomial.svg")?;
    let matplotlib = [
        ("n", "70.000", 9.00, 94.53),
        ("i", "49.000", 53.37, 84.03),
        ("2", "49.000", 45.75, 28.91),
    ];
    let (across, up) = place(&drawing, "k", "70.000").unwrap_or_default();
    for (letter, size, right, above) in matplotlib {
        let (x, y) = place(&drawing, letter, size).unwrap_or_default();
        let found = (x - across, up - y);
        assert!(
            (found.0 - right).abs() < 0.5 && (found.1 - above).abs() < 0.5,
            "{letter}: {found:?}\n{drawing}"
        );
    }
    Ok(())
}
