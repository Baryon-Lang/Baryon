//! Axes that go by logarithms on both sides of 0 (roadmap 3.15.78, decision 0046), built and run:
//! their ranges, ticks and labels are matplotlib 3.11.2's.

use super::{baryon_build, package, panic_report, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// The label that the element `text` of an SVG file writes, without its markup.
fn label(text: &str) -> String {
    text.split('<')
        .filter_map(|part| part.split_once('>'))
        .map(|(_, words)| words)
        .collect()
}

/// Where the tick that the line `path` draws lies: how far down the page for one of the y axis,
/// whose ends are at one height, and else how far across.
fn place(path: &str, upright: bool) -> f64 {
    let start = path.split_once(" d=\"M").map_or("", |(_, rest)| rest);
    let start = start.split('L').next().unwrap_or("");
    let side = usize::from(upright);
    start
        .split(' ')
        .nth(side)
        .and_then(|number| number.parse().ok())
        .unwrap_or(f64::NAN)
}

/// The ranges of twelve axes, and each tick and label of eleven of them, are matplotlib's.
#[test]
fn ticks_lie_as_in_matplotlib() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/symlog.byn");
    let directory = package("plot-symlog", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let reference = include_str!("../fixtures/plotting/matplotlib_symlog.txt");
    let ranges: Vec<&str> = reference.lines().take(12).collect();
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed.lines().collect::<Vec<_>>(), ranges);

    let drawn = fs::read_to_string(directory.join("symlog.svg"))?;
    let lines: Vec<&str> = drawn.lines().collect();
    // A label of this scale is a formula, which is written in parts at a place of its own.
    let ticks: Vec<(&str, String)> = lines
        .windows(2)
        .filter(|pair| pair[1].starts_with("<text transform="))
        .map(|pair| (pair[0], label(pair[1])))
        .collect();
    for (k, line) in reference.lines().skip(12).enumerate() {
        let words: Vec<&str> = line.split(' ').collect();
        let (path, written) = &ticks[k];
        assert_eq!(written, words[2], "{line}");
        let there: f64 = words[1].parse().unwrap_or(f64::NAN);
        let here = place(path, words[0] == "y");
        assert!((here - there).abs() < 0.01, "{line}: {here}");
    }
    Ok(())
}

/// A width of the even part that is not above 0 panics, where matplotlib raises `ValueError`.
#[test]
fn an_even_part_has_a_width() -> io::Result<()> {
    let program = "import byplot as plt\n\n\ndef main() -> None:\n    ax = plt.axes()\n    \
                   ax.set_yscale(\"symlog\", linthresh=0.0)\n";
    let directory = package("plot-symlog-width", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert_eq!(ran.status.code(), Some(101));
    let report = panic_report(&ran);
    assert!(
        report.starts_with("panic: assertion failed: 'linthresh' must be positive, not 0.0"),
        "{report}"
    );
    Ok(())
}
