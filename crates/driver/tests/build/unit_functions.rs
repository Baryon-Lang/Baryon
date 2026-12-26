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
