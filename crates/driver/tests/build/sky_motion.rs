//! Velocities through `SkyCoord` transforms and the local standards of rest (roadmap 4.2.18.14 and
//! 4.2.18.15), against `AstroPy` 8.0.3, which wrote the expected output with
//! `tests/fixtures/sky_motion/astropy_lines.py`, the same program.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// How far a number may be from `AstroPy`'s, as a part of the largest on its line: a few rounding
/// steps, which differ because `AstroPy` changes units on the way.
const BOUND: f64 = 1e-13;

/// The numbers of `line`, with 0 for a word.
fn numbers(line: &str) -> Vec<f64> {
    line.split(' ')
        .map(|word| word.parse().unwrap_or(0.0))
        .collect()
}

/// Asserts that the line `got` has the words of `want`, and each number within [`BOUND`] of the
/// largest number of `want`, or of 1.
fn agrees(got: &str, want: &str) {
    let (mine, theirs) = (numbers(got), numbers(want));
    assert_eq!(mine.len(), theirs.len(), "{got}\nAstroPy: {want}");
    let largest = theirs.iter().fold(1.0_f64, |most, one| most.max(one.abs()));
    for ((word, wanted), (one, other)) in got
        .split(' ')
        .zip(want.split(' '))
        .zip(mine.iter().zip(&theirs))
    {
        let close = (one - other).abs() <= BOUND * largest;
        let same = word == wanted || (word.parse::<f64>().is_ok() && close);
        assert!(same, "{got}\nAstroPy: {want}");
    }
}

/// Builds `program` as the package `name` and compares each line it prints with `expected`.
fn compared(name: &str, program: &str, expected: &str) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    assert_eq!(printed.lines().count(), expected.lines().count());
    for (got, want) in printed.lines().zip(expected.lines()) {
        agrees(got, want);
    }
    Ok(())
}

/// Nine stars turned between the fixed frames and taken into the three standards of rest and back,
/// one at a time and as one coordinate, have `AstroPy`'s proper motions and radial velocities.
#[test]
fn velocities_go_through_transforms_as_in_astropy() -> io::Result<()> {
    compared(
        "sky-motion",
        include_str!("../fixtures/sky_motion/main.byn"),
        include_str!("../fixtures/sky_motion/expected.txt"),
    )
}

/// A star that a transform brought into ICRS and that then moved is where it moved to in every frame
/// after, one or many: the transform had left the x, y and z of one without an `obstime`, and they
/// stayed in use (#3954).
#[test]
fn a_moved_star_stays_moved_through_the_next_transform() -> io::Result<()> {
    compared(
        "sky-motion-stays",
        include_str!("../fixtures/sky_motion/stays.byn"),
        include_str!("../fixtures/sky_motion/stays.txt"),
    )
}

/// What `AstroPy` refuses with a `TypeError`, a direction or part of a velocity taken into a
/// standard of rest, and a velocity read after a transform not built for one, stop the program
/// with a message, for one position and for many.
#[test]
fn velocities_that_cannot_be_carried_stop_the_program() -> io::Result<()> {
    let refused = [
        (
            "SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg).lsrk",
            "a direction cannot enter or leave a local standard of rest: give it a distance",
        ),
        (
            "SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg).galacticlsr",
            "a direction cannot enter or leave a local standard of rest: give it a distance",
        ),
        (
            "SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg, distance=3.0 * u.pc, \
             radial_velocity=4.0 * u.km / u.s).lsrd",
            "a local standard of rest needs a proper motion and a radial velocity",
        ),
        (
            "SkyCoord(ra=Array([1.0]) * u.deg, dec=Array([2.0]) * u.deg).lsr",
            "a direction cannot enter or leave a local standard of rest: give it a distance",
        ),
        (
            "SkyCoord(ra=Array([1.0]) * u.deg, dec=Array([2.0]) * u.deg, \
             distance=Array([3.0]) * u.pc, radial_velocity=Array([4.0]) * (u.km / u.s)).lsrk",
            "a local standard of rest needs a proper motion and a radial velocity",
        ),
        (
            "SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg, \
             radial_velocity=4.0 * u.km / u.s).transform_to(SEEN).radial_velocity",
            "radial velocities are not carried through this transform yet",
        ),
        (
            "SkyCoord(ra=Array([1.0]) * u.deg, dec=Array([2.0]) * u.deg, \
             pm_ra_cosdec=Array([3.0]) * (u.mas / u.yr), \
             pm_dec=Array([4.0]) * (u.mas / u.yr)).transform_to(SEEN).pm_dec",
            "proper motions are not carried through this transform yet",
        ),
    ];
    for (index, (expression, message)) in refused.iter().enumerate() {
        let expression = expression.replace("SEEN", "GCRS(obstime=Time(\"2026-01-01\"))");
        let program = format!(
            "from astrobaryon import units as u\n\
             from astrobaryon.coordinates import GCRS, SkyCoord\n\
             from astrobaryon.time import Time\n\n\n\
             def main() -> Raises[None, ValueError | OSError | IERSRangeError]:\n    \
             moved = {expression}\n    print(\"no\")\n"
        )
        .replace(
            "import Time\n",
            "import Time\nfrom astrobaryon.utils.iers import IERSRangeError\n",
        );
        let name = format!("sky-motion-refused-{index}");
        let directory = package(&name, &[("main.byn", &program)])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert!(!ran.status.success(), "{expression}");
        assert!(stderr(&ran).contains(message), "{}", stderr(&ran));
    }
    Ok(())
}

/// The example of the reference page prints what the page shows.
#[test]
fn the_reference_s_rest_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-frames.md");
    let section = page.split("## At rest among the stars").nth(1);
    let section = section.unwrap_or_default();
    let block = |start: &str| {
        let after = section.split(start).nth(1).unwrap_or_default();
        after.split("```").next().unwrap_or_default().to_owned()
    };
    prints(
        "sky-motion-page",
        &block("```python\n"),
        &block("```text\n"),
    )
}
