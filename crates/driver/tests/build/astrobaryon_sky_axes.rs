//! `AstroBaryon`'s plots with axes in sky coordinates, `WCSAxes` of
//! `astrobaryon.visualization.wcsaxes` (roadmap 4.2.10.3): the ticks, labels and grid lines
//! `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_sky_axes/`, the errors and what a plot
//! keeps between writes, and the example of its reference page.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// How far, in pixels, a tick or the end of a piece of a grid line may lie from `AstroPy`'s. A
/// coordinate's last bit is a few billionths of a pixel in the smallest recorded image, whose
/// pixels are 3.6 milliarcseconds.
const TOLERANCE: f64 = 1e-7;

/// The number in the line `line` that may differ from `AstroPy`'s, how many places it sums, and
/// the rest of the line, or `None` for a line of text alone.
fn measured(line: &str) -> Option<(f64, f64, Vec<&str>)> {
    let mut words: Vec<&str> = line.split(' ').collect();
    match words[0] {
        "b" | "l" => Some((words.remove(1).parse().ok()?, 1.0, words)),
        "line" => {
            let count: f64 = words[1].parse().ok()?;
            Some((words.remove(2).parse().ok()?, count.max(1.0), words))
        }
        _ => None,
    }
}

/// Fifteen images, from a fifth of an arcsecond of sky to all of it, turned, across the pole and
/// across 0h, and with chosen formats, counts and steps, have `AstroPy`'s labels on the same
/// edges, and its ticks and grid lines within [`TOLERANCE`].
#[test]
fn ticks_labels_and_grids_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_sky_axes/ticks.byn");
    let directory = package("astrobaryon-sky-axes", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let recorded = include_str!("../fixtures/astrobaryon_sky_axes/ticks.txt");
    assert_eq!(printed.lines().count(), recorded.lines().count());
    for (ours, theirs) in printed.lines().zip(recorded.lines()) {
        match (measured(ours), measured(theirs)) {
            (Some((place, count, rest)), Some((expected, _, same))) => {
                assert_eq!(rest, same, "{ours} is not AstroPy's {theirs}");
                let away = (place - expected).abs() / count;
                assert!(away <= TOLERANCE, "{ours} is {away} pixels from {theirs}");
            }
            _ => assert_eq!(ours, theirs),
        }
    }
    Ok(())
}

/// Formats that are none, a system without a sky and a view off it raise `ValueError`; a plot is
/// the same plot after it is written; positions land on their pixels in any frame; what the
/// program marks itself stays; and a PDF file holds the raised letters of a right ascension.
#[test]
fn sky_axes_raise_keep_and_place() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_sky_axes/behaviour.byn");
    let directory = package("astrobaryon-sky-axes-behaviour", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/astrobaryon_sky_axes/behaviour.txt")
    );
    let pdf = fs::read(directory.join("pair.pdf"))?;
    // The outlines of the raised h and m, whose codes are 168 and 169.
    let raised = b" 168 /g136 169 /g137";
    assert!(pdf.windows(raised.len()).any(|part| part == raised));
    Ok(())
}

/// The reference page's example draws its field with the labels the page tells of.
#[test]
fn the_sky_axes_page_s_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-sky-axes.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let directory = package("astrobaryon-sky-axes-page", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("field.svg"))?;
    for label in [
        "13ʰ30ᵐ00ˢ",
        "29ᵐ45ˢ",
        "30ˢ",
        "47°12'",
        "10'",
        "08'",
        "Declination",
    ] {
        assert!(
            drawn.contains(&format!(">{label}<")),
            "{label} is not in the figure"
        );
        assert!(label == "Declination" || page.contains(&format!("`{label}`")));
    }
    Ok(())
}
