//! One colorbar for a grid of plots and the texts at the ticks of colorbars (roadmap 3.15.90,
//! decision 0046), built and run: every place is matplotlib 3.11.2's.

use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::process::Command;

/// Where matplotlib puts the axes and the bar of the first and the third figure, with the left, the
/// top, the width and the height of each in points.
const PLACES: [(&str, &[[f64; 4]]); 2] = [
    (
        "beside.svg",
        &[
            [63.0, 58.85, 142.04, 94.69],
            [233.44, 58.85, 142.04, 94.69],
            [63.0, 210.05, 142.04, 94.69],
            [233.44, 210.05, 142.04, 94.69],
            [395.01, 70.92, 11.09, 221.76],
        ],
    ),
    (
        "under.svg",
        &[
            [72.0, 30.24, 131.29, 126.13],
            [229.55, 30.24, 131.29, 126.13],
            [387.11, 30.24, 131.29, 126.13],
            [72.0, 195.17, 446.4, 22.32],
        ],
    ),
];

/// The place of each image in the drawing `svg`, which fills its axes or its bar.
fn images(svg: &str) -> Vec<[f64; 4]> {
    svg.lines()
        .filter(|line| line.starts_with("<image"))
        .map(|line| {
            let words: Vec<&str> = line.split('"').collect();
            [1, 3, 5, 7].map(|k| words[k].parse().unwrap_or(f64::NAN))
        })
        .collect()
}

/// `fig.colorbar` takes its room from every axes as matplotlib does, beside them or under them,
/// `tight_layout` makes room for it, a second one replaces the first, and `format` writes the
/// numbers of every kind of colorbar.
#[test]
fn a_figure_has_one_colorbar_for_all_its_axes() -> io::Result<()> {
    let program = include_str!("../fixtures/plotting/figure_bar.byn");
    let directory = package("plot-figure-bar", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    for (name, places) in PLACES {
        let drawn = images(&fs::read_to_string(directory.join(name))?);
        assert_eq!(drawn.len(), places.len(), "{name}");
        for (here, there) in drawn.iter().flatten().zip(places.iter().flatten()) {
            assert!((here - there).abs() < 0.006, "{name}: {here} {there}");
        }
    }
    for (name, expected) in [
        (
            "beside.svg",
            include_str!("../fixtures/plotting/figure_bar_beside.svg"),
        ),
        (
            "fitted.svg",
            include_str!("../fixtures/plotting/figure_bar_fitted.svg"),
        ),
        (
            "under.svg",
            include_str!("../fixtures/plotting/figure_bar_under.svg"),
        ),
        (
            "formats.svg",
            include_str!("../fixtures/plotting/figure_bar_formats.svg"),
        ),
    ] {
        let drawn = fs::read_to_string(directory.join(name))?;
        assert_eq!(drawn, expected, "{name} differs from the reference file");
    }
    Ok(())
}
