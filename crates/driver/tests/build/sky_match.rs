//! Catalog matching for `SkyCoord` arrays (roadmap 4.2.4.5), `match_to_catalog_sky` and
//! `search_around_sky` with their module-level forms, checked against `AstroPy` 8.0.3: every
//! index, angle and distance, and every error message, to the bit on Linux. The program and its
//! expected output are written by `tests/fixtures/sky_match/generate.py`, through the public
//! `astrobaryon.coordinates` module, as a user's program reaches it.
//!
//! Off Linux each number is checked as `sky_coord.rs` checks its own: the platform's maths
//! library rounds some sines and cosines differently, which moves angles by far less than the
//! bound the chief designer set for it (card 169).

use super::sky_coord::close;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Positions matched to a catalog and searched for close pairs, across frames, with and
/// without distances, print what `AstroPy` prints for the same calls.
#[test]
fn catalog_matches_and_searches_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/sky_match/main.byn");
    let directory = package("sky_match", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = include_str!("../fixtures/sky_match/expected.txt");
    if cfg!(target_os = "linux") {
        assert_eq!(printed, expected);
    } else {
        assert_eq!(printed.lines().count(), expected.lines().count());
        for (got, want) in printed.lines().zip(expected.lines()) {
            close(got, want);
        }
    }
    Ok(())
}

/// The worked example `docs/examples/cross_match.byn` prints what the same program prints in
/// `AstroPy` 8.0.3, given in `docs/reference/sky-matching.md`.
#[test]
fn cross_match_example_matches_astropy() -> io::Result<()> {
    let program = include_str!("../../../../docs/examples/cross_match.byn");
    let directory = package("example-cross-match", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let expected = "0 0 0.06701116235373916 matched\n\
        1 1 0.2663449258909679 matched\n\
        2 2 1.0960179711826825 matched\n\
        3 4 0.21798830731073113 matched\n\
        4 3 26.834620609000307 no match\n\
        pair 0 0 0.06701116231849417\n\
        pair 1 1 0.2663449259016638\n\
        pair 2 2 1.0960179711882565\n\
        pair 3 4 0.21798830731251825\n";
    if cfg!(target_os = "linux") {
        assert_eq!(printed, expected);
    } else {
        assert_eq!(printed.lines().count(), expected.lines().count());
        for (got, want) in printed.lines().zip(expected.lines()) {
            let got: Vec<&str> = got.split(' ').collect();
            let want: Vec<&str> = want.split(' ').collect();
            assert_eq!(got.len(), want.len(), "{got:?} {want:?}");
            for (value, recorded) in got.iter().zip(&want) {
                match (value.parse::<f64>(), recorded.parse::<f64>()) {
                    // Arcseconds: one microarcsecond, the platform bound of card 169.
                    (Ok(value), Ok(recorded)) => assert!((value - recorded).abs() <= 1e-6),
                    _ => assert_eq!(value, recorded),
                }
            }
        }
    }
    Ok(())
}
