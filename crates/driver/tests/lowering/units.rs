//! Lowering of comparisons of quantities inside lists and tuples (roadmap 1.9.2287).

use crate::lower;

/// The code of `same`, which compares a list, a tuple and a value that may be `None` of the type
/// `left` with those of the type `right`.
fn comparisons(left: &str, right: &str) -> String {
    let program = format!(
        "from astrobaryon import units as u\n\n\n\
         def same(a: list[{left}], b: list[{right}], c: tuple[{left}, int], \
         d: tuple[{right}, int], e: {left} | None, f: {right} | None) -> bool:\n\
         \x20   return a == b and c < d and e == f and a.index(a[0]) == 0\n"
    );
    lower(&program, "same")
}

/// Two quantities of one unit compile to the code of two plain numbers, and only a change of unit
/// adds a multiplication.
#[test]
fn one_unit_costs_nothing() {
    let plain = comparisons("f64", "f64");
    let metres = "Quantity[u.m]";
    assert_eq!(comparisons(metres, metres), plain);
    let converted = comparisons(metres, "Quantity[u.km]");
    assert_eq!(converted.matches(", 1000.0_f64)").count(), 4, "{converted}");
}
