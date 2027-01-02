//! What a program that saves one small plot is made of (roadmap 3.15.109). Its build time grows
//! with every function the compiler builds for it, so the drawing functions are to be built
//! once, for the `Page` of `figure_page`, and not for each format, and what long data needs is
//! to stay out.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;

/// A line through two points, saved as a PNG file.
const PROGRAM: &str = r#"import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([0.0, 1.0], [0.0, 1.0])
    ax.savefig("o.png")
"#;

/// The names in the executable show which functions were built: each drawing function for a `Page`
/// alone, and neither the sort by parts nor a font that is put together when the program runs.
///
/// # Errors
///
/// Fails when the program cannot be built.
#[test]
fn a_small_plot_builds_its_drawing_functions_once() -> io::Result<()> {
    let directory = package("plotting-once", &[("main.byn", PROGRAM)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let bytes = fs::read(&executable)?;
    let holds = |name: &str| {
        bytes
            .windows(name.len())
            .any(|window| window == name.as_bytes())
    };
    assert!(holds("axes_draw.draw_axes[<std>.figure_page.Page]"));
    for name in [
        "[<std>.backend_agg.RendererAgg]",
        "[<std>.backend_pdf.RendererPDF]",
        "[<std>.backend_svg.RendererSVG]",
        "[<std>.tight_layout.Extent]",
        "<std>.radix_order.",
    ] {
        assert!(!holds(name), "the program holds `{name}`");
    }
    Ok(())
}
