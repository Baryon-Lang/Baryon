//! The TESS period search in `bench/applications/tess` (roadmap 4.2.14.4), built and run on
//! two synthetic light curves and one with no good points: its catalog holds what the `AstroPy`
//! 8.0.3 program beside it, `search.py`, finds in the same files.

use super::{Scratch, baryon_build, package, stderr};
use std::io;
use std::path::PathBuf;
use std::process::Command;

/// The files of the search.
const SEARCH: [(&str, &str); 6] = [
    (
        "main.byn",
        include_str!("../../../../bench/applications/tess/main.byn"),
    ),
    (
        "folded.byn",
        include_str!("../../../../bench/applications/tess/folded.byn"),
    ),
    (
        "light_curve.byn",
        include_str!("../../../../bench/applications/tess/light_curve.byn"),
    ),
    (
        "shape.byn",
        include_str!("../../../../bench/applications/tess/shape.byn"),
    ),
    (
        "star.byn",
        include_str!("../../../../bench/applications/tess/star.byn"),
    ),
    (
        "transit.byn",
        include_str!("../../../../bench/applications/tess/transit.byn"),
    ),
];

/// The catalog `search.py` wrote for the same files, as `show.byn` prints it.
const CATALOG: &str = include_str!("../fixtures/tess_search/catalog.txt");

/// The end of what the search prints: the second star's light follows a wave too closely for it
/// to be a candidate.
const SUMMARY: &str = "stars 3\nfailed 1\n1 candidates\n\
    TIC 11: 1.7003 days, 0.995% deep, 5 transits, signal to noise 877\n";

/// Builds the package `name` of `files` and returns its directory and program.
fn built(name: &str, files: &[(&str, &str)]) -> io::Result<(Scratch, PathBuf)> {
    let directory = package(name, files)?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    Ok((directory, program))
}

/// The search finds each star's transits and wave, records a star it cannot search as such,
/// and draws the figure it is asked for.
#[test]
fn the_tess_search_finds_what_astropy_finds() -> io::Result<()> {
    let sector = include_str!("../fixtures/tess_search/sector.byn");
    let show = include_str!("../fixtures/tess_search/show.byn");
    let (directory, write_sector) = built("tess-sector", &[("main.byn", sector)])?;
    let (_built_in, search) = built("tess-search", &SEARCH)?;
    let (_shown_in, show) = built("tess-show", &[("main.byn", show)])?;
    let made = Command::new(write_sector)
        .current_dir(&directory)
        .output()?;
    assert!(made.status.success(), "{}", stderr(&made));
    let ran = Command::new(search)
        .args([
            "sector",
            "catalog.fits",
            "--shapes",
            "shapes.fits",
            "--figure",
            "folded.png",
            "--stars",
            "11",
            "22",
        ])
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let summary = String::from_utf8_lossy(&ran.stdout);
    assert!(summary.ends_with(SUMMARY), "{summary}");
    assert!(directory.join("folded.png").exists());
    assert!(directory.join("shapes.fits").exists());
    let shown = Command::new(show)
        .arg("catalog.fits")
        .current_dir(&directory)
        .output()?;
    assert_eq!(String::from_utf8_lossy(&shown.stdout), CATALOG);
    Ok(())
}

/// What `shape.byn` prints when the light a planet hides is right, and the measured length, size
/// and depth of a transit made from it are within three of their stated errors.
const SHAPE: &str = "True\nTrue\nTrue\n0.0 1.0\n7 6\nlength True True\nratio True True\n\
    depth True True\nTrue True\nTrue\n0\n";

/// The search's measurement of a transit finds the length, depth and size it was made with, gives
/// the same answer twice, and leaves out a star with no transit in its light curve.
#[test]
fn a_transit_measures_as_it_was_made() -> io::Result<()> {
    let main = include_str!("../fixtures/tess_search/shape.byn");
    let mut files = vec![("main.byn", main)];
    files.extend(SEARCH.iter().filter(|(name, _)| {
        ["shape.byn", "transit.byn", "light_curve.byn", "star.byn"].contains(name)
    }));
    let (_built_in, program) = built("tess-shape", &files)?;
    let ran = Command::new(program).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), SHAPE);
    Ok(())
}
