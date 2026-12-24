//! What the pages on coordinates and time of `AstroPy`'s guide write, against the text `AstroPy`
//! 8.0.3 printed for the same programs. `tests/fixtures/sky_guide/generate.py` runs them as
//! Python and records it.

use super::sky_shown::{assert_as_astropy, printed};
use std::io;

/// A unit given by itself to an angle, a distance, a position and an image, two in a tuple, one
/// held in a variable, and one that is no angle's (roadmap 4.2.18.28).
#[test]
fn a_unit_given_by_itself_is_taken_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-units",
        include_str!("../fixtures/sky_guide/units.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/units.txt"));
    Ok(())
}

/// Lists times and divided by a unit, written in place, held in a variable, from a function and
/// two deep, and the positions they make (roadmap 4.2.18.29).
#[test]
fn a_list_times_a_unit_is_an_array_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-lists",
        include_str!("../fixtures/sky_guide/lists.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/lists.txt"));
    Ok(())
}

/// Positions made from lists of numbers and of texts, from galactic numbers and in frames given as
/// objects, one and many (roadmap 4.2.18.31).
#[test]
fn positions_are_made_from_lists_and_frames_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-made",
        include_str!("../fixtures/sky_guide/made.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/made.txt"));
    Ok(())
}

/// The time an FK4 position prints when only its equinox was given, and `c.fk4` of a position in
/// FK4 already, which is the position itself (roadmap 4.2.18.31).
#[test]
fn a_position_in_fk4_prints_its_equinox_as_its_time() -> io::Result<()> {
    let ran = printed(
        "sky-guide-fk4",
        include_str!("../fixtures/sky_guide/fk4.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/fk4.txt"));
    Ok(())
}

/// `Angle`, `Longitude` and `Latitude` of lists of numbers and of texts and of other angles, and
/// what each refuses (roadmap 4.2.18.32).
#[test]
fn angles_are_made_from_lists_and_texts_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-angles",
        include_str!("../fixtures/sky_guide/angles.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/angles.txt"));
    Ok(())
}

/// Distances in space across every pair of frames, `==` and `!=` with what each refuses, a star
/// moved for a span of time, and the point halfway between two (roadmap 4.2.18.30).
#[test]
fn positions_are_compared_and_moved_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-compared",
        include_str!("../fixtures/sky_guide/compared.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/compared.txt"));
    Ok(())
}

/// The angles of a transformed position in degrees, as `AstroPy` gives them (roadmap 4.2.18.40).
#[test]
fn transformed_angles_are_in_degrees() -> io::Result<()> {
    let ran = printed(
        "sky-guide-degrees",
        include_str!("../fixtures/sky_guide/degrees.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/degrees.txt"));
    Ok(())
}
