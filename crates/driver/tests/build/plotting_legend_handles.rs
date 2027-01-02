//! Legends that a program puts together (roadmap 3.15.103, decision 0046), built and run. The
//! drawing is the reference file that was laid beside matplotlib 3.11.2's.

use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// Lines, markers, boxes and a circle in one list, names in place of their own, a name that begins
/// with `_`, and a later legend of what is drawn.
#[test]
fn a_legend_shows_the_entries_it_is_given() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/legend_handles.byn");
    let directory = package("plot-handles", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let text = |name: &str| fs::read_to_string(directory.join(name));
    assert_eq!(
        text("entries.svg")?,
        include_str!("../fixtures/plotting/legend_handles.svg")
    );
    let named = text("named.svg")?;
    assert!(named.contains(">Cold<") && named.contains(">Hot<"));
    assert!(!named.contains(">drawn<") && !named.contains(">own<"));
    assert!(!text("hidden.svg")?.contains("drawn"), "no legend at all");
    assert!(text("drawn.svg")?.contains(">drawn<"));
    Ok(())
}

/// What matplotlib raises `ValueError` for panics with what is wrong.
#[test]
fn an_entry_that_cannot_be_drawn_panics() -> io::Result<()> {
    let cases = [
        (
            "plt.Line2D([0], [0, 1])",
            "Line2D needs as many x as y: it has 1 and 2",
        ),
        ("plt.Patch(alpha=2.0)", "alpha (2.0) is outside 0-1 range"),
    ];
    for (k, (entry, message)) in cases.iter().enumerate() {
        let program = format!(
            "import byplot as plt\n\n\ndef main():\n    \
             plt.axes().legend(handles=[{entry}])\n"
        );
        let directory = package(&format!("plot-handles-{k}"), &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{entry}: {}", stderr(&output));
        let ran = Command::new(&executable).current_dir(&directory).output()?;
        assert!(
            panic_report(&ran).contains(message),
            "{entry}: {}",
            stderr(&ran)
        );
    }
    Ok(())
}
