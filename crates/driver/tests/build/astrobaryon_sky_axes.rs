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
        "b" | "l" | "t" | "r" => Some((words.remove(1).parse().ok()?, 1.0, words)),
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
    same_ticks(
        "astrobaryon-sky-axes",
        include_str!("../fixtures/astrobaryon_sky_axes/ticks.byn"),
        include_str!("../fixtures/astrobaryon_sky_axes/ticks.txt"),
    )
}

/// Nine overlays, from a field to all the sky, over a pole, in six frames and with chosen formats
/// and counts, have `AstroPy`'s labels, names, ticks and grid lines at the top and the right.
#[test]
fn overlays_match_astropy() -> io::Result<()> {
    same_ticks(
        "astrobaryon-sky-overlays",
        include_str!("../fixtures/astrobaryon_sky_axes/overlays.byn"),
        include_str!("../fixtures/astrobaryon_sky_axes/overlays.txt"),
    )
}

/// An overlay refuses a frame without angles and a spectrum, is drawn the same again after the plot
/// is written, leaves the axes the program attached alone, measures a longitude where the
/// declination comes first, and has only its grid on an oval map.
#[test]
fn overlays_raise_keep_and_measure() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_sky_axes/overlays_behaviour.byn");
    let directory = package(
        "astrobaryon-sky-overlays-behaviour",
        &[("main.byn", program)],
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/astrobaryon_sky_axes/overlays_behaviour.txt")
    );
    Ok(())
}

/// Plots over fifteen systems of one axis, wavelengths, frequencies, velocities and others, forward
/// and backward and in other units, have `AstroPy`'s names, labels and ticks.
#[test]
fn spectra_match_astropy() -> io::Result<()> {
    same_ticks(
        "astrobaryon-spectrum-axes",
        include_str!("../fixtures/astrobaryon_sky_axes/spectra.byn"),
        include_str!("../fixtures/astrobaryon_sky_axes/spectra.txt"),
    )
}

/// Runs `program` as the package `name` and compares what it prints with `recorded`, line by line,
/// each place within [`TOLERANCE`].
fn same_ticks(name: &str, program: &str, recorded: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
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

/// A plot over one axis is the same plot after it is written; digits after the point are those of
/// the unit asked for; energies in joules, far below 1, have ticks; and a unit, a format or a frame
/// that does not fit raises `ValueError`.
#[test]
fn spectra_keep_and_raise() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_sky_axes/spectra_behaviour.byn");
    let directory = package(
        "astrobaryon-spectrum-axes-behaviour",
        &[("main.byn", program)],
    )?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/astrobaryon_sky_axes/spectra_behaviour.txt")
    );
    Ok(())
}

/// The reference page's spectrum is drawn, with its name and labels.
#[test]
fn the_page_s_spectrum_is_drawn() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-sky-axes.md");
    let section = page.split("## A spectrum\n").nth(1).unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let directory = package("astrobaryon-spectrum-axes-page", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("spectrum.svg"))?;
    for text in [">6500<", ">6600<", ">Wavelength (Å)<", ">Flux<"] {
        assert!(drawn.contains(text), "{text}");
    }
    Ok(())
}

/// The reference page's overlay is drawn with its names and the labels the page tells of.
#[test]
fn the_page_s_overlay_is_drawn() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-sky-axes.md");
    let section = page
        .split("## A second system of coordinates\n")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let directory = package("astrobaryon-sky-overlay-page", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("both.svg"))?;
    for text in ["104°", "107°", "68°40'", "69°20'"] {
        assert!(drawn.contains(&format!(">{text}<")), "{text}");
        assert!(page.contains(&format!("`{text}`")), "{text}");
    }
    for name in [">Galactic longitude<", ">Galactic latitude<"] {
        assert!(drawn.contains(name), "{name}");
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

/// The four numbers of a white box of `shapes.svg`, or `None` for any other line of the file.
fn white_box(line: &str) -> Option<Vec<f64>> {
    let inside = line.strip_prefix("<rect x=\"")?;
    let (numbers, rest) = inside.split_once("\" fill=\"")?;
    let numbers = numbers.split("\" ").map(|part| {
        let digits = part.rsplit('"').next().unwrap_or(part);
        digits.parse().ok()
    });
    if rest.starts_with("#ffffff") {
        numbers.collect()
    } else {
        None
    }
}

/// `SphericalCircle` and `Quadrangle` pass through `AstroPy`'s pixels, within [`TOLERANCE`], and
/// `add_beam` and `add_scalebar` put their boxes where matplotlib does: a box with a label within
/// half a point, since the two measure text differently, any other within the SVG's digits.
#[test]
fn sky_shapes_beams_and_scale_bars_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_sky_axes/shapes.byn");
    let directory = package("astrobaryon-sky-axes-shapes", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let recorded = include_str!("../fixtures/astrobaryon_sky_axes/shapes.txt");
    let (boxes, corners): (Vec<&str>, Vec<&str>) =
        recorded.lines().partition(|line| line.starts_with("box "));
    let mut lines = printed.lines();
    for expected in &corners {
        let ours = lines.next().unwrap_or_default();
        let near = ours.split(' ').zip(expected.split(' ')).all(|(a, b)| {
            match (a.parse::<f64>(), b.parse::<f64>()) {
                (Ok(a), Ok(b)) => (a - b).abs() <= TOLERANCE,
                _ => a == b,
            }
        });
        assert!(near && !ours.is_empty(), "{ours} is not {expected}");
    }
    let rest: Vec<&str> = lines.collect();
    assert_eq!(rest[..2], ["back True", "edges #ff0000 '' '' #000000"]);
    assert!(rest[2].starts_with("ValueError: Coordinate frame name \"nowhere\" is not"));
    assert_eq!(
        rest[3..],
        [
            "ValueError: Expected 2 world coordinates, got 3",
            "KeyError"
        ]
    );
    let drawn = fs::read_to_string(directory.join("shapes.svg"))?;
    let found: Vec<Vec<f64>> = drawn.lines().filter_map(white_box).collect();
    assert_eq!(found.len(), boxes.len());
    for (index, (ours, expected)) in found.iter().zip(&boxes).enumerate() {
        let allowed = if index < 3 { 0.005 } else { 0.5 };
        for (a, b) in ours.iter().zip(expected.split(' ').skip(1)) {
            let b: f64 = b.parse().unwrap_or(f64::NAN);
            assert!((a - b).abs() <= allowed, "{ours:?} is not {expected}");
        }
    }
    Ok(())
}

/// The page's figure with a circle, a field, a beam and a scale bar is drawn.
#[test]
fn the_page_s_shapes_are_drawn() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-sky-axes.md");
    let block = page.split("```python\n").nth(2).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let directory = package("astrobaryon-sky-axes-shapes-page", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("center.svg"))?;
    assert!(drawn.contains(">30 arcmin<"));
    assert_eq!(drawn.lines().filter_map(white_box).count(), 1);
    Ok(())
}

/// Three maps of the whole sky in an oval frame, two projections centered and one that is not and
/// whose edge cuts the pole off, have `AstroPy`'s ticks and labels, and no others: ticks within a
/// hundredth of a point, labels within half a point. Writing a map twice writes the same file,
/// and `RectangularFrame` is the frame a map has without one.
#[test]
fn oval_frames_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_sky_axes/ovals.byn");
    let directory = package("astrobaryon-sky-axes-ovals", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let read = |name: &str| fs::read_to_string(directory.join(format!("{name}.svg")));
    let recorded = include_str!("../fixtures/astrobaryon_sky_axes/ovals.txt");
    for (name, titles) in [("galactic", 0), ("radec", 2), ("half", 0)] {
        let drawn = read(name)?;
        let ticks: Vec<Vec<f64>> = drawn.lines().filter_map(tick).collect();
        let labels: Vec<(f64, f64, &str)> = drawn.lines().filter_map(label).collect();
        let (mut marked, mut named) = (0, 0);
        for line in recorded.lines() {
            let words: Vec<&str> = line.split(' ').collect();
            if words[1] != name {
                continue;
            }
            let places: Vec<f64> = words[2..]
                .iter()
                .filter_map(|word| word.parse().ok())
                .collect();
            if words[0] == "tick" {
                marked += 1;
                let same = |ours: &Vec<f64>| {
                    ours.iter()
                        .zip(&places)
                        .all(|(place, expected)| (place - expected).abs() < 0.01)
                };
                assert!(ticks.iter().any(same), "{line} is not in {ticks:?}");
            } else {
                named += 1;
                // An SVG file places the baseline, 2.6 points under the middle of a digit. The
                // raised h of an hour lifts the middle of AstroPy's label by another 1.2.
                let raised = if words[4].ends_with('ʰ') { 1.2 } else { 0.0 };
                let same = |ours: &(f64, f64, &str)| {
                    ours.2 == words[4]
                        && (ours.0 - places[0]).abs() < 0.5
                        && (ours.1 - 2.6 + raised - places[1]).abs() < 0.5
                };
                assert!(labels.iter().any(same), "{line} is not in {labels:?}");
            }
        }
        assert_eq!((ticks.len(), labels.len()), (marked, named + titles));
    }
    assert_eq!(read("first")?, read("galactic")?);
    assert_eq!(read("rectangle")?, read("usual")?);
    Ok(())
}

/// The two ends of the tick an SVG line draws, or `None` for a line that draws none: a tick is the
/// only open black outline of two points.
fn tick(line: &str) -> Option<Vec<f64>> {
    let (path, style) = line.strip_prefix("<path d=\"M")?.split_once('"')?;
    if !style.contains("fill=\"none\" stroke=\"#000000\"") {
        return None;
    }
    let ends: Vec<f64> = path
        .split([' ', 'L'])
        .filter_map(|place| place.parse().ok())
        .collect();
    (ends.len() == 4).then_some(ends)
}

/// The place and the text of a level text of an SVG file, or `None` for any other line.
fn label(line: &str) -> Option<(f64, f64, &str)> {
    let (x, rest) = line.strip_prefix("<text x=\"")?.split_once("\" y=\"")?;
    let (y, rest) = rest.split_once('"')?;
    let text = rest.split_once('>')?.1.strip_suffix("</text>")?;
    Some((x.parse().ok()?, y.parse().ok()?, text))
}

/// The reference page's map of the whole sky is drawn, with its names and labels.
#[test]
fn the_page_s_whole_sky_is_drawn() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-sky-axes.md");
    let block = page.split("```python\n").nth(3).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let directory = package("astrobaryon-sky-axes-oval-page", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let drawn = fs::read_to_string(directory.join("sky.svg"))?;
    for text in [">270°<", ">−60°<", ">Galactic longitude<"] {
        assert!(drawn.contains(text), "{text}");
    }
    Ok(())
}
