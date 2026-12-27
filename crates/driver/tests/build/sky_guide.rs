//! What the pages on coordinates and time of `AstroPy`'s guide write, against the text `AstroPy`
//! 8.0.3 printed for the same programs. `tests/fixtures/sky_guide/generate.py` runs them as
//! Python and records it.

use super::examples::prints;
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

/// Times joined, given another format, scale and precision, put in order and averaged, across a
/// leap second and 10 picoseconds apart (roadmap 4.2.18.33).
#[test]
fn times_are_joined_ordered_and_averaged_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-times",
        include_str!("../fixtures/sky_guide/times.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/times.txt"));
    Ok(())
}

/// Intervals multiplied, divided, added to a quantity, compared and put in order, one and many on
/// either side (roadmap 4.2.18.34).
#[test]
fn intervals_are_multiplied_divided_and_compared_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-intervals",
        include_str!("../fixtures/sky_guide/intervals.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/intervals.txt"));
    Ok(())
}

/// The programs of the page on times that make them from an interval and turn them into
/// `datetime`s print the text beside them (roadmaps 4.2.18.33 and 4.2.18.61).
#[test]
fn the_page_on_times_prints_what_it_says() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-time.md");
    for (package, section) in [
        ("sky-guide-page", "The same times from an interval"),
        ("sky-guide-datetime", "## To and from `datetime`"),
    ] {
        let mut blocks = page.split(section).nth(1).unwrap_or_default().split("```");
        let program = blocks.nth(1).unwrap_or_default();
        let text = blocks.nth(1).unwrap_or_default();
        let ran = printed(package, program.trim_start_matches("python\n"))?;
        assert_eq!(ran, text.trim_start_matches("text\n"), "{section}");
    }
    Ok(())
}

/// Every frame printed by itself, with no attributes, some and all of them, and the equinox of
/// those that have one (roadmap 4.2.18.35).
#[test]
fn a_frame_by_itself_prints_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-frames",
        include_str!("../fixtures/sky_guide/frames.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/frames.txt"));
    Ok(())
}

/// The time and place a frame gives, defaults included, and the proper motions named after an
/// ecliptic frame's angles (roadmap 4.2.18.39).
#[test]
fn a_frame_gives_its_attributes_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-attributes",
        include_str!("../fixtures/sky_guide/attributes.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/attributes.txt"));
    Ok(())
}

/// Lines of `AstroPy`'s own tutorials: many angles and distances wrapped, written and
/// chosen (roadmap 4.2.18.42).
#[test]
fn many_angles_and_distances_read_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-tutorials",
        include_str!("../fixtures/sky_guide/tutorials.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/tutorials.txt"));
    Ok(())
}

/// 600 angles and positions, written on every core, have the texts each has alone, NaN and negative
/// ones included, and a separator that cannot be used raises among many as it does among few
/// (roadmap 4.2.18.76).
#[test]
fn many_angles_are_written_as_each_is_alone() -> io::Result<()> {
    prints(
        "sky-guide-many-texts",
        r#"import math

from astrobaryon import units as u
from astrobaryon.coordinates import Angle, SkyCoord


def main() -> Raises[None, ValueError]:
    values = Array.linspace(-80.0, 80.0, 600)
    values[7] = math.nan
    angles = Angle(values * u.deg)
    texts = angles.to_string(sep=":", precision=2, alwayssign=True)
    print(texts[0], texts[7], texts[599])
    print(texts == [
        Angle(value * u.deg).to_string(sep=":", precision=2, alwayssign=True) for value in values
    ])
    values[7] = 1.0
    stars = SkyCoord((values + 100.0) * u.deg, values * u.deg)
    print(stars.to_string("hmsdms") == [
        SkyCoord((value + 100.0) * u.deg, value * u.deg).to_string("hmsdms") for value in values
    ])
    for count in [3, 600]:
        try:
            print(len(Angle(values[:count] * u.deg).to_string(sep=":-/|")))
        except ValueError as error:
            print(error)
        try:
            print(len(stars[:count].to_string("hours")))
        except ValueError as error:
            print(error)
"#,
        "\
-80:00:00.00 nan +80:00:00.00
True
True
Invalid separator specification for converting angle to string.
Invalid style.  Valid options are: hmsdms,dms,decimal
Invalid separator specification for converting angle to string.
Invalid style.  Valid options are: hmsdms,dms,decimal
",
    )
}

/// The text of a `WCS` (roadmap 4.2.18.41).
#[test]
fn a_wcs_prints_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-wcs-text",
        include_str!("../fixtures/sky_guide/wcs_text.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/wcs_text.txt"));
    Ok(())
}

/// What a position carries into another frame: its equinox, or none, the observer of a body seen
/// from a place on the Earth, and no time of observation its own frame lacks (issues #2836, #2837
/// and #2838, roadmap 4.2.18.44).
#[test]
fn a_position_carries_what_it_does_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-carried",
        include_str!("../fixtures/sky_guide/carried.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/carried.txt"));
    Ok(())
}

/// The small methods of times, angles, places and positions, one and many: UT1 − UTC, the formats
/// `galexsec` and `stardate`, shapes, bounds, geocentric places and offsets (roadmap 4.2.18.45).
#[test]
fn small_methods_of_sky_values_are_astropy_s() -> io::Result<()> {
    let ran = printed(
        "sky-guide-small",
        include_str!("../fixtures/sky_guide/small.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/small.txt"));
    Ok(())
}

/// `HeliocentricEclipticIAU76` and `GalacticLSR`: positions and motions into them, out of them and
/// made in them, one and many, and their texts (roadmap 4.2.18.46).
#[test]
fn the_frames_of_orbits_and_of_galactic_rest_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-fixed-frames",
        include_str!("../fixtures/sky_guide/fixed_frames.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/fixed_frames.txt"));
    Ok(())
}

/// The TPV distortion of survey cameras, by its name and by SCAMP's older one, with every term
/// and beside SIP cards: positions, the way back, footprints and the header written (roadmap
/// 4.2.18.47).
#[test]
fn a_survey_camera_s_distortion_matches_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-tpv",
        include_str!("../fixtures/sky_guide/tpv.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/tpv.txt"));
    Ok(())
}

/// Headers of spectral cubes and radio images, whose image `celestial`, `sub` and `naxis=` take
/// out, and solar images in every unit of angle (roadmap 4.2.18.48).
#[test]
fn cubes_and_solar_images_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-cubes",
        include_str!("../fixtures/sky_guide/cubes.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/cubes.txt"));
    Ok(())
}

/// The points of spectra and cubes, one axis, three or four, by every method that takes them
/// (roadmap 4.2.18.49).
#[test]
fn spectra_and_cubes_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-spectra",
        include_str!("../fixtures/sky_guide/spectra.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/spectra.txt"));
    Ok(())
}

/// Every projection of `astrobaryon_wcs_shapes`, across its map and past the edge, and the whole
/// sky back (roadmap 4.2.18.50).
#[test]
fn all_sky_and_parameterized_projections_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-projections",
        include_str!("../fixtures/sky_guide/projections.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/projections.txt"));
    Ok(())
}

/// Headers with `RA` and `DEC` axes of no projection, more axes than `NAXIS` and pixels off a
/// `HEALPix` map (roadmap 4.2.18.51, issues #2938 and #2939).
#[test]
fn unusual_headers_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-wcs-headers",
        include_str!("../fixtures/sky_guide/wcs_headers.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/wcs_headers.txt"));
    Ok(())
}

/// Angles in minutes and seconds of arc, `mas` and `uas`, made from numbers, texts and quantities,
/// converted, added, wrapped and written (roadmap 4.2.18.58).
#[test]
fn angles_in_small_units_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-small-units",
        include_str!("../fixtures/sky_guide/small_units.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/small_units.txt"));
    Ok(())
}

/// The plain angle of a longitude and of a latitude, one and many, added and written (roadmap
/// 4.2.18.59).
#[test]
fn plain_angles_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-plain-angles",
        include_str!("../fixtures/sky_guide/plain_angles.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/plain_angles.txt"));
    Ok(())
}

/// The sine of an angle, positions from a table of two columns and from many pixels, a site
/// written as text, and whether two positions share a frame (roadmap 4.2.18.60).
#[test]
fn everyday_forms_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-everyday",
        include_str!("../fixtures/sky_guide/everyday.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/everyday.txt"));
    Ok(())
}

/// Positions and angles read from arrays of texts, a table's columns (roadmap 4.2.18.63).
#[test]
fn columns_of_text_are_read_as_in_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-columns",
        include_str!("../fixtures/sky_guide/columns.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/columns.txt"));
    Ok(())
}

/// UTC times plus many intervals, and their differences, to the last bit across leap seconds and
/// the years when UTC drifted (roadmap 4.2.18.62).
#[test]
fn times_moved_by_many_intervals_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-steps",
        include_str!("../fixtures/sky_guide/steps.byn"),
    )?;
    assert_eq!(ran, include_str!("../fixtures/sky_guide/steps.txt"));
    Ok(())
}

/// A time read as a `datetime`, moved to a time zone, rounded to the microsecond and made from
/// one, for one time and for many, and the years and leap seconds none holds (roadmap
/// 4.2.18.61).
#[test]
fn datetimes_of_times_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-moments",
        include_str!("../fixtures/sky_guide/moments.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/moments.txt"));
    Ok(())
}

/// Hard inputs give `AstroPy`'s numbers, its missing values and its errors: odd texts of angles and
/// hours past a day, a proper motion at a distance of 0, positions no neighbour can be found for,
/// none at all, counts of seconds no scale reaches, the density of a flat model at any redshift,
/// and one pixel at a time (roadmap 4.2.18.64).
#[test]
fn hard_inputs_match_astropy() -> io::Result<()> {
    let ran = printed(
        "sky-guide-hard",
        include_str!("../fixtures/sky_guide/hard.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/hard.txt"));
    Ok(())
}

/// A table of positions with another number of columns than two is an error that says so.
#[test]
fn a_table_of_positions_has_two_columns() -> io::Result<()> {
    let ran = printed(
        "sky-guide-three-columns",
        "\
from astrobaryon.coordinates import SkyCoord

def main() -> None:
    try:
        print(SkyCoord(Array([[1.0, 2.0, 3.0]]), unit=\"deg\"))
    except ValueError as error:
        print(error)
",
    )?;
    assert_eq!(
        ran,
        "a table of positions has 2 columns, the two angles, found 3\n"
    );
    Ok(())
}

/// Positions written as texts and as numbers in a frame given as an object, one and many, a
/// longitude beside a quantity, a motion beside one text, a list of positions and an FK4 frame at
/// a time written as text, with what each refuses (roadmap 4.2.18.75).
#[test]
fn positions_are_written_every_way_the_guide_shows() -> io::Result<()> {
    let ran = printed(
        "sky-guide-ways",
        include_str!("../fixtures/sky_guide/ways.byn"),
    )?;
    assert_as_astropy(&ran, include_str!("../fixtures/sky_guide/ways.txt"));
    Ok(())
}
