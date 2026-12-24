//! The errors a program written for 0.5.0 meets in 1.0.0: each shows what to write now, so that the
//! message alone is enough to repair the line (roadmap 0.8.41).

use driver::Session;

/// The notes of the errors of `program`, in order.
fn notes(program: &str) -> Vec<String> {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", program) {
        return vec![error.to_string()];
    }
    session
        .check()
        .iter()
        .flat_map(|diagnostic| {
            let text = diagnostics::render(diagnostic, &session).to_string();
            text.lines()
                .filter_map(|line| line.trim_start().strip_prefix("= note: "))
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Positions that came as a list come as one `SkyCoord`, whose `each` gives the list.
#[test]
fn a_list_of_positions_is_what_each_gives() {
    let program = "\
from astrobaryon.coordinates import SkyCoord


def show(places: list[SkyCoord]):
    print(len(places))


def main(stars: SkyCoord[Array[f64, 1]], found: SkyCoord[Array[f64, 1]] | None):
    show(stars)
    show(found)
    kept: list[SkyCoord] = stars[1:]
";
    let shown = notes(program);
    let note = |value: &str, when: &str| {
        format!("one `SkyCoord` holds them all: `{value}.each()` gives them as a list{when}")
    };
    assert!(shown.contains(&note("stars", "")), "{shown:#?}");
    assert!(
        shown.contains(&note("found", ", where it is not `None`")),
        "{shown:#?}"
    );
    assert!(shown.contains(&note("stars[1:]", "")), "{shown:#?}");
}

/// `t.datetime` was text and is a `datetime`, and the first argument of `to_datetime` was the way
/// of a leap second and is a time zone, as in `AstroPy`.
#[test]
fn a_datetime_is_not_text() {
    let program = "\
from astrobaryon.time import Time


def main() -> Raises[None, ValueError]:
    t = Time(\"2026-01-01\")
    day: str = t.datetime
    print(day, t.to_datetime(\"silent\"), t.to_datetime(\"UTC\"))
";
    assert_eq!(
        notes(program),
        [
            "`str(t.datetime)` is its text",
            "give it by name: `leap_second_strict=\"silent\"`",
            "a time zone is `timezone.utc`, or `timezone(timedelta(hours=2))` for one two hours \
             east of it",
        ]
    );
}

/// An orientation has a unit now, so it cannot stand in a list beside plain numbers.
#[test]
fn a_list_of_numbers_takes_the_value_of_a_quantity() {
    let program = "\
from astrobaryon import units as u


def main():
    orientation = 12.0 * u.deg
    print([1.0, orientation])
    print([orientation, 1.0])
";
    let note = "a quantity's number alone is its `.value`, and `.to_value(...)` gives it in a unit \
                you name";
    assert_eq!(notes(program), [note, note]);
}

/// The class of the photometry table is gone, and a field that no page described is private.
#[test]
fn names_that_are_gone_say_what_took_their_place() {
    let program = "\
from astrobaryon.time import Time
from photutils.aperture import PhotometryTable


def flux(table: PhotometryTable) -> f64:
    return 1.0


def main() -> Raises[None, ValueError]:
    print(Time(\"2026-01-01\").scale_code)
";
    let shown = notes(program);
    for note in [
        "`aperture_photometry` gives a data frame: `DataFrame[ApertureRow]`, or \
         `DataFrame[SkyApertureRow]` with `wcs=`",
        "`scale_code` is private to the library; the reference lists what a `Time` has",
    ] {
        assert!(shown.iter().any(|line| line == note), "{shown:#?}");
    }
}
