//! `fit_wcs_from_points`, `pixel_to_pixel`, `celestial_frame_to_wcs`, `is_proj_plane_distorted`,
//! `non_celestial_pixel_scales` and `local_partial_pixel_derivatives` of `astrobaryon.wcs.utils`,
//! and images in FK4 (roadmap 4.2.18.5), against `AstroPy` 8.0.3 as
//! `tests/fixtures/wcs_fit/generate.py` recorded it.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Asserts that `got` is the word `want`, or a number no further than `bound` from it.
fn near(got: &str, want: &str, bound: f64, line: usize) {
    if got == want {
        return;
    }
    let apart = match (got.parse::<f64>(), want.parse::<f64>()) {
        (Ok(got), Ok(want)) => (got - want).abs(),
        _ => f64::INFINITY,
    };
    assert!(
        apart <= bound,
        "line {line}: {got}, but AstroPy gives {want}"
    );
}

/// Systems fitted to stars in four frames, with and without distortion, from a projection's code
/// and from a system, and what the other functions make of them and of images in five frames, are
/// `AstroPy`'s within the distance each expected line starts with.
#[test]
fn fits_and_frames_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs_fit/main.byn");
    let directory = package("wcs-fit", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/wcs_fit/expected.txt");
    assert_eq!(
        printed.lines().count(),
        expected.lines().count(),
        "{printed}"
    );
    for (index, (got, want)) in printed.lines().zip(expected.lines()).enumerate() {
        let got: Vec<&str> = got.split(' ').collect();
        let want: Vec<&str> = want.split(' ').collect();
        assert_eq!(got.len(), want.len(), "line {}: {got:?}", index + 1);
        let bound = want[0].parse().unwrap_or(0.0);
        for (got, want) in got.iter().zip(&want) {
            near(got, want, bound, index + 1);
        }
    }
    Ok(())
}

/// What cannot be fitted or judged says why, in `AstroPy`'s words where it has them.
#[test]
fn refused_fits_say_why() -> io::Result<()> {
    prints(
        "wcs-fit-refused",
        include_str!("../fixtures/wcs_fit/refused.byn"),
        include_str!("../fixtures/wcs_fit/refused.expected"),
    )
}

/// The example of the reference page, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_fitting_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let section = page
        .split("## Fitting a system to stars")
        .nth(1)
        .unwrap_or_default();
    let block = section.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = section.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("wcs-fit-page", program, shown)
}
