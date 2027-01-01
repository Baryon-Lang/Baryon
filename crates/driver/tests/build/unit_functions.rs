//! Functions, built-ins and array methods of quantities, their SI, CGS and base forms, and units
//! and quantities as text (roadmap 3.35.1).
//!
//! The program and the output it must print are written by
//! `tests/fixtures/unit_functions/generate.py` from `AstroPy` 8.0.3, with the correctly rounded
//! functions Baryon has in place of the C library's, so every digit is compared on every platform.

use super::examples::prints;
use std::io;

/// Each of the fixture's 150 lines, an expression valid in both languages, prints what `AstroPy`
/// prints.
#[test]
fn functions_of_quantities_print_what_astropy_prints() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/main.byn");
    let expected = include_str!("../fixtures/unit_functions/expected.txt");
    prints("unit-functions", program, expected)
}

/// A unit's kind under each of its names, two units compared, and equivalencies given without their
/// name print what `AstroPy` prints. The call in `far().unit` runs, though its type alone
/// answers.
#[test]
fn questions_of_a_unit_print_what_astropy_prints() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/questions.byn");
    let expected = include_str!("../fixtures/unit_functions/questions.txt");
    prints("unit-questions", program, expected)
}

/// The calls in an expression run once when only its unit is read, by `print`, an f-string, a
/// name, a comparison or text, and one of them may raise (issue #3184).
#[test]
fn a_unit_runs_the_calls_it_is_read_from() -> io::Result<()> {
    let program = "\
import astrobaryon.units as u


def checked(x: f64) -> Raises[f64, ValueError]:
    if x < 0.0:
        raise ValueError(f\"negative: {x}\")
    return x


def main():
    left = [Array([f64(i), 1.0]) * u.m for i in range(8)]
    print(left.pop().unit)
    print(len(left))
    print(f\"{left.pop().unit}\")
    print(len(left))
    unit = left.pop().unit
    print(unit, len(left))
    print(left.pop().unit == u.m)
    print(len(left))
    print(left.pop().to(u.km).unit.to_string(\"latex\"))
    print(len(left))
    print(str((left.pop() * 2.0).unit))
    print(len(left))
    print(2.0 * left.pop().unit)
    print(len(left))
    print(f\"{left.pop().unit:>4s}|\")
    print(len(left))
    try:
        print((checked(-1.0) * u.m).unit)
    except ValueError as error:
        print(error)
";
    let expected = "\
m
7
m
6
m 5
True
4
$\\mathrm{km}$
3
m
2
2.0 m
1
   m|
0
negative: -1.0
";
    prints("unit-of-a-call", program, expected)
}

/// A conditional of units runs the branch it takes and not the other, once each, and so does a
/// unit in a list that is computed early for `print`.
#[test]
fn a_conditional_of_units_runs_one_branch() -> io::Result<()> {
    let program = "\
import astrobaryon.units as u


def far(tag: str) -> Quantity[u.km]:
    print(tag, end=\" \")
    return 1.0 * u.km


def ask(answer: bool) -> bool:
    print(\"asked\", end=\" \")
    return answer


def main():
    unit = far(\"a\").unit if ask(False) else far(\"b\").unit
    print(unit)
    print(far(\"a\").unit if ask(True) else far(\"b\").unit)
    print(2.0 * (far(\"a\").unit if ask(False) else far(\"b\").unit))
    print(f\"{far(chr(97)).unit if ask(True) else far(chr(98)).unit}\")
    print(str(far(\"a\").unit if ask(True) else far(\"b\").unit))
    print([far(str(i)).unit for i in range(2)][1])
";
    let expected = "\
asked b km
asked a km
asked b 2.0 km
asked a km
asked a km
0 1 km
";
    prints("unit-of-a-conditional", program, expected)
}

/// The example of the reference page, read from the page itself, prints what the page shows.
#[test]
fn the_reference_s_functions_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/quantity-functions.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("unit-functions-page", program, shown)
}

/// Each of 84 units and products has the text `AstroPy` writes for a FITS file, or raises
/// `ValueError` where `AstroPy` does; and the page's example of a header prints what it shows.
#[test]
fn units_have_astropy_s_text_for_fits_files() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/fits.byn");
    let expected = include_str!("../fixtures/unit_functions/fits.txt");
    prints("unit-for-fits", program, expected)?;
    let page = include_str!("../../../../docs/reference/quantity-functions.md");
    let block = page.split("```python\n").nth(4).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(3).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("unit-for-fits-page", program, shown)
}

/// Units as catalogs and X-ray spectra write them, `cds` and `ogip`, are `AstroPy`'s texts
/// (roadmap 3.35.7).
#[test]
fn units_have_astropy_s_text_for_catalogs_and_spectra() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/archives.byn");
    let expected = include_str!("../fixtures/unit_functions/archives.txt");
    prints("unit-archives", program, expected)
}

/// Where the two formats differ from `AstroPy` on purpose: no digit of a number is lost, a unit
/// the CDS has no name for is written by its own, and what a reader of the format could not read,
/// a number alone or a power that is not whole, raises `ValueError`.
#[test]
fn units_for_catalogs_and_spectra_lose_nothing() -> io::Result<()> {
    let program = r#"from astrobaryon import units as u


def main() -> Raises[None, ValueError]:
    print((u.electron / u.s).to_string("cds"))
    print(u.cycle.to_string("cds"))
    print(u.solMass.to_string("ogip"))
    print(u.lsec.to_string("ogip"))
    print(u.dex(u.cm / u.s**2).to_string("cds"))
    try:
        print((u.m**0.5).to_string("cds"))
    except ValueError as error:
        print(error)
    try:
        print((u.solMass / u.kg).to_string("ogip"))
    except ValueError as error:
        print(error)
    try:
        print((u.Jy / u.beam).to_string("ogip"))
    except ValueError as error:
        print(error)
"#;
    let expected = "\
electron.s-1
6.283185307179586rad
1.988409870698051e+30 kg
299792458 m
[cm.s-2]
the format cannot write the unit 'm(1/2)', with a power not whole
the OGIP standard cannot write the unit 'solMass / kg', a number alone
the OGIP standard has no unit 'beam'
";
    prints("unit-archives-kept", program, expected)
}

/// Quantities with `precision=`, 75 units as `VOTable`s write them and the kinds that
/// `u.get_physical_type` gives are `AstroPy`'s texts.
#[test]
fn texts_with_a_precision_and_vounits_are_astropy_s() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/text.byn");
    let expected = include_str!("../fixtures/unit_functions/text.txt");
    prints("unit-texts", program, expected)
}

/// A call in the unit given to `to`, `to_value` or `Quantity` runs once, after the value before it
/// and before what follows, for one number, an array and a library's class, and may raise
/// (issue #3194).
#[test]
fn a_conversion_runs_the_calls_in_its_unit() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/target_calls.byn");
    let expected = include_str!("../fixtures/unit_functions/target_calls.txt");
    prints("unit-target-calls", program, expected)
}

/// A call that gives the unit itself, not the `.unit` of a quantity, runs once: `pop` of a list and
/// of a dict and a function of your own, printed, named, discarded, multiplied, given to `to`, in
/// an f-string and in one branch of a conditional (issue #3190).
#[test]
fn a_call_that_gives_a_unit_runs() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/unit_calls.byn");
    let expected = include_str!("../fixtures/unit_functions/unit_calls.txt");
    prints("unit-calls", program, expected)
}

/// `Quantity` of a list of numbers or of quantities, `unit.to` of a list, `decompose(bases=...)`
/// and the unit of an empty text or of a number print what `AstroPy` prints (roadmap 3.35.14).
#[test]
fn lists_and_chosen_base_units_print_what_astropy_prints() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/lists.byn");
    let expected = include_str!("../fixtures/unit_functions/lists.txt");
    prints("unit-lists", program, expected)
}

/// The calls in a list given to `Quantity` or to `unit.to` run once each, in the order written,
/// with the call that gives the unit (roadmap 3.35.14).
#[test]
fn a_list_given_a_unit_runs_its_calls_once() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/list_calls.byn");
    let expected = include_str!("../fixtures/unit_functions/list_calls.txt");
    prints("unit-list-calls", program, expected)
}

/// A list whose item raises, given to `Quantity` or to `unit.to`, leaves no memory behind and
/// changes nothing when no item raises, also where the error is forwarded out of a function
/// (roadmap 3.35.14).
#[test]
fn a_list_whose_item_raises_frees_what_it_built() -> io::Result<()> {
    let program = include_str!("../fixtures/unit_functions/list_raises.byn");
    let expected = include_str!("../fixtures/unit_functions/list_raises.txt");
    assert_eq!(
        super::unwind_leaks::memchecked("unit-list-raises", program)?,
        expected
    );
    Ok(())
}

/// An array borrowed from the caller, a field of one, an element and a slice, returned where
/// another unit is named, is a new array in it, and the caller's stays as it was (decision 0078,
/// point 4; roadmap 3.35.7).
#[test]
fn a_borrowed_array_is_returned_in_another_unit() -> io::Result<()> {
    let program = "\
from astrobaryon import units as u

Kilometres = u.Quantity[Array[f64, 1], u.km]
Metres = u.Quantity[Array[f64, 1], u.m]


class Track(Struct):
    length: Metres


def in_metres(length: Kilometres) -> Metres:
    return length


def maybe(length: Kilometres, wanted: bool) -> Metres | None:
    if wanted:
        return length
    return None


def whole(track: Track) -> Kilometres:
    return track.length


def first(lengths: list[Kilometres]) -> Metres:
    return lengths[0]


def rest(length: Kilometres) -> Metres:
    return length[1:]


def longer(length: InOut[Kilometres]) -> Metres:
    length[0] = 3.0 * u.km
    return length


def main():
    a = Array([1.0, 2.0]) * u.km
    b = in_metres(a)
    b[0] = 5.0 * u.m
    print(a, b)
    print(maybe(a, True), maybe(a, False))
    track = Track(a.copy())
    print(whole(track), track)
    print(first([a.copy()]), rest(a))
    c = longer(a)
    print(a, c)
";
    let expected = "\
[1. 2.] km [   5. 2000.] m
[1000. 2000.] m None
[1. 2.] km Track(length=[1000. 2000.] m)
[1000. 2000.] m [2000.] m
[3. 2.] km [3000. 2000.] m
";
    prints("units-returned-array", program, expected)
}
