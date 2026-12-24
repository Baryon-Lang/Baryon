//! What `print` and f-strings write for sky positions, angles, times, distances and places
//! (roadmap 4.2.18.23), and the arithmetic of angles and distances (4.2.18.24), against the text
//! `AstroPy` 8.0.3 wrote for the same program.
//! `tests/fixtures/sky_shown/generate.py` runs the programs as Python and records it.

use super::{baryon_build, package, panic_report, program_command, stderr};
use std::fmt::Write as _;
use std::io;

/// The reference page of what these classes print.
const PAGE: &str = include_str!("../../../../docs/reference/printing-sky-values.md");

/// What the program `text`, built in the package `name`, prints.
pub(super) fn printed(name: &str, text: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&executable)
        .current_dir(&directory)
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The text of `line` with its numbers and spaces taken out, and the numbers.
fn apart(line: &str) -> (String, Vec<f64>) {
    let mut words = String::new();
    let mut numbers = Vec::new();
    for piece in line.split(|letter: char| " ()[],=<>".contains(letter)) {
        match piece.parse::<f64>() {
            Ok(number) => numbers.push(number),
            Err(_) => words.push_str(piece),
        }
    }
    (words, numbers)
}

/// Compares `actual` with what `AstroPy` printed: character for character on Linux. Elsewhere the
/// maths library may round a last bit differently, which can move the eighth digit shown, so the
/// words are compared and each number to 1e-7 of its size.
pub(super) fn assert_as_astropy(actual: &str, expected: &str) {
    for (at, (ours, theirs)) in actual.lines().zip(expected.lines()).enumerate() {
        if cfg!(target_os = "linux") {
            assert_eq!(ours, theirs, "line {}", at + 1);
            continue;
        }
        let (our_words, our_numbers) = apart(ours);
        let (their_words, their_numbers) = apart(theirs);
        assert_eq!(our_words, their_words, "line {}", at + 1);
        assert_eq!(our_numbers.len(), their_numbers.len(), "line {}", at + 1);
        for (our, their) in our_numbers.iter().zip(&their_numbers) {
            let near = (our - their).abs() <= 1e-7 * their.abs().max(1.0);
            assert!(near || our.is_nan() && their.is_nan(), "{ours}\n{theirs}");
        }
    }
    assert_eq!(actual.lines().count(), expected.lines().count());
}

/// Angles in each unit, distances, places, times in each format and intervals, one, a few and
/// more than a thousand, by `print`, `!r`, inside a list and with formats.
#[test]
fn angles_times_and_places_print_as_astropy_s() -> io::Result<()> {
    let ran = printed(
        "sky-shown-values",
        include_str!("../fixtures/sky_shown/values.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_shown/values.txt"));
    Ok(())
}

/// Positions in every frame, with and without a distance and a motion, one, a few and more than
/// a thousand.
#[test]
fn positions_print_as_astropy_s() -> io::Result<()> {
    let ran = printed(
        "sky-shown-positions",
        include_str!("../fixtures/sky_shown/positions.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_shown/positions.txt"));
    Ok(())
}

/// Sums, differences, products and quotients of angles and distances in every unit, one and many,
/// with each other, with quantities and with numbers, and their comparisons (roadmap 4.2.18.24).
#[test]
fn arithmetic_of_angles_and_distances_matches_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-shown-arithmetic",
        include_str!("../fixtures/sky_shown/arithmetic.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_shown/arithmetic.txt"));
    Ok(())
}

/// The reference's program prints what the page says, `AstroPy`'s own text.
#[test]
fn the_reference_s_printing_example_runs() -> io::Result<()> {
    let block = |start: &str| {
        let after = PAGE.split(start).nth(1).unwrap_or_default();
        after.split("```\n").next().unwrap_or_default().to_owned()
    };
    let ran = printed("sky-shown-page", &block("```python\n"))?;
    assert_as_astropy(&ran, &block("```text\n"));
    Ok(())
}

/// A format outside those of the reference stops the program and names itself, those that Python
/// refuses among them: two signs, and a space, a sign or an underscore in a number.
#[test]
fn a_format_no_angle_takes_is_reported() -> io::Result<()> {
    let refused = [
        "latex", ">>9.2f", "+-8.1f", "8 .2f", "8.+2f", "1_0.1f", "8.f", "8.2g", ".13f",
    ];
    let mut program = "import sys\n\nfrom astrobaryon import units as u\n\
                       from astrobaryon.coordinates import Angle\n\n\n\
                       def main() -> Raises[None, ValueError]:\n    \
                       a = Angle(10.5 * u.deg)\n    chosen = int(sys.argv[1])\n"
        .to_owned();
    for (index, format) in refused.iter().enumerate() {
        let _ = write!(
            program,
            "    if chosen == {index}:\n        print(f\"{{a:{format}}}\")\n"
        );
    }
    let directory = package("sky-shown-refused", &[("main.byn", &program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (index, format) in refused.iter().enumerate() {
        let ran = program_command(&executable)
            .arg(index.to_string())
            .output()?;
        assert_ne!(ran.status.code(), Some(0), "{format}");
        let report = panic_report(&ran);
        assert!(report.contains(&format!("`{format}`")), "{report}");
    }
    Ok(())
}
