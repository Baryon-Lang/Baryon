//! `AstroPy`'s functions of angles and points (roadmap 4.2.18.1): `angular_separation`,
//! `offset_by`, `rotation_matrix`, `get_constellation`, `match_coordinates_3d` and the others of
//! `docs/reference/sky-functions.md`, reached through `astrobaryon.coordinates` as a user's
//! program reaches them.
//!
//! The program and the output it must print are written by
//! `tests/fixtures/sky_functions/generate.py` from `AstroPy` 8.0.3, and every digit is compared.

use super::examples::prints;
use std::io;

/// Points at random, equal, opposite and at the poles, one and many, in numbers, quantities and
/// positions' angles, print what `AstroPy` prints.
#[test]
fn functions_of_angles_and_points_match_astropy() -> io::Result<()> {
    prints(
        "sky-functions",
        include_str!("../fixtures/sky_functions/main.byn"),
        include_str!("../fixtures/sky_functions/expected.txt"),
    )
}

/// The errors, the limits given in another unit, which a library function converts as any other
/// does (roadmap 4.2.18.2), and the random points: the same for one seed, over the whole sphere.
#[test]
fn refused_points_say_why() -> io::Result<()> {
    prints(
        "sky-functions-refused",
        include_str!("../fixtures/sky_functions/refused.byn"),
        include_str!("../fixtures/sky_functions/refused.expected"),
    )
}

/// Stokes parameters by number and by letters, one and many, their masks and errors, as `AstroPy`
/// 8.0.3 prints them (roadmap 4.2.18.65).
#[test]
fn stokes_parameters_are_numbers_and_letters() -> io::Result<()> {
    prints(
        "stokes-parameters",
        include_str!("../fixtures/sky_functions/stokes.byn"),
        include_str!("../fixtures/sky_functions/stokes.expected"),
    )
}

/// The examples of the reference page, read from the page itself, print what the page shows.
#[test]
fn the_reference_s_functions_examples_run() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/sky-functions.md");
    let programs = page.split("```python\n").skip(1);
    let outputs = page.split("```text\n").skip(1);
    for (number, (program, shown)) in programs.zip(outputs).enumerate() {
        let program = &program[..program.find("```").unwrap_or_default()];
        let shown = &shown[..shown.find("```").unwrap_or_default()];
        prints(&format!("sky-functions-page-{number}"), program, shown)?;
    }
    Ok(())
}
