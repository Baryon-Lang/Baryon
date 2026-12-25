//! `AstroPy`'s representations of a point in `astrobaryon.coordinates` (roadmap 4.2.18.71): the
//! numbers `AstroPy` 8.0.3 recorded in `tests/fixtures/astrobaryon_representations/`, what they
//! print and refuse, and the example of their reference page.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// How far a number may lie from `AstroPy`'s, as a share of the largest in its line: some fifty
/// last bits, where the largest difference on Linux is six.
const TOLERANCE: f64 = 1e-14;

/// The name a line of `points.txt` starts with, and the numbers behind it.
fn measured(line: &str) -> (Vec<&str>, Vec<f64>) {
    let words = line.split(' ');
    let (numbers, name): (Vec<&str>, Vec<&str>) =
        words.partition(|word| word.parse::<f64>().is_ok());
    let numbers = numbers.iter().filter_map(|word| word.parse().ok());
    (name, numbers.collect())
}

/// Each class to and from the others, sums, products, means and turns, one point and many, the
/// three ellipsoids, a point moved by a velocity, and what a `SkyCoord` gives: 460 lines of
/// `AstroPy`'s numbers, within [`TOLERANCE`].
#[test]
fn representations_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_representations/points.byn");
    let directory = package("sky-representations", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let printed = String::from_utf8_lossy(&ran.stdout);
    let recorded = include_str!("../fixtures/astrobaryon_representations/points.txt");
    assert_eq!(printed.lines().count(), recorded.lines().count());
    for (ours, theirs) in printed.lines().zip(recorded.lines()) {
        let ((name, numbers), (same, expected)) = (measured(ours), measured(theirs));
        assert_eq!((name, numbers.len()), (same, expected.len()));
        let largest = expected
            .iter()
            .fold(0.0_f64, |most, number| most.max(number.abs()));
        for (number, wanted) in numbers.iter().zip(&expected) {
            let away = (number - wanted).abs();
            assert!(away <= TOLERANCE * largest, "{ours} is not {theirs}");
        }
    }
    Ok(())
}

/// How each class prints, plain numbers, indices and ranges, a function that leaves the unit
/// open, a direction as a `UnitSphericalRepresentation`, and `AstroPy`'s errors.
#[test]
fn representations_print_index_and_refuse() -> io::Result<()> {
    prints(
        "sky-representations-behaviour",
        include_str!("../fixtures/astrobaryon_representations/behaviour.byn"),
        include_str!("../fixtures/astrobaryon_representations/behaviour.txt"),
    )
}

/// The first example of the reference page prints what the page shows.
#[test]
fn the_reference_s_representations_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-representations.md");
    let program = page.split("```python\n").nth(1).unwrap_or_default();
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    prints(
        "sky-representations-page",
        &program[..program.find("```").unwrap_or_default()],
        &shown[..shown.find("```").unwrap_or_default()],
    )
}

/// Points at random in a ball lie within its radius, an eighth of them in the inner half and half
/// of them north, make a `SkyCoord`, and refuse a negative count or radius.
#[test]
fn random_points_fill_a_ball_evenly() -> io::Result<()> {
    prints(
        "sky-representations-volume",
        include_str!("../fixtures/astrobaryon_representations/volume.byn"),
        "100000 True
True True
True
[ True]
negative dimensions are not allowed
Distance must be >= 0. To allow negative distance values, you must explicitly pass in a \
         `Distance` object with the argument 'allow_negative=True'.
100000
",
    )
}
