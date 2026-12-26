//! Units of measure in the compiler (roadmap 3.35, decision 0078): what the checker says
//! where a unit would be dropped without a word, and where a power, a `Quantity` type or a
//! unit's definition is written in a form the record does not allow. The rendered diagnostics
//! are compared in full, as is the error for a view of a quantity passed beside the quantity
//! moved. What it says where units do not combine is in `tests/units.rs`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// The units the programs import as `u`, defined as the units library will define its table.
const UNITS: &str = include_str!("fixtures/quantities/units.byn");

/// Checks `text` as the `main.byn` of a package that also holds [`UNITS`] as `units.byn`, and
/// returns every diagnostic, rendered and joined by blank lines. An empty string means the
/// package is clean.
fn check(text: &str) -> String {
    let mut session = Session::new();
    for (name, source) in [("units.byn", UNITS), ("main.byn", text)] {
        if let Err(error) = session.add_file(name, source) {
            return error.to_string();
        }
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A built-in or an array method whose result's unit is not built yet is an error, not a number
/// without a unit.
#[test]
fn what_would_drop_the_unit_is_reported() {
    let program = r"
import units as u


def main():
    d = 2.0 * u.km
    xs = Array([1.0, 2.0]) * u.m
    print(f64(d))
    print(xs.prod())
    print(not d, ~d, u.km + u.m, -u.km, u.km < u.m)
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `f64` takes a plain number, not a quantity in `km`
 --> main.byn:7:15
  |
7 |     print(f64(d))
  |               ^ another kind of unit
  = note: `km` reduces to `1000 m`; its number is `.value`, or `.to_value(...)` in a unit you name

error: `prod` on a quantity is not built yet
 --> main.byn:8:11
  |
8 |     print(xs.prod())
  |           ^^^^^^^^^ not built yet
  = note: call it on the numbers, `.value.prod(...)`, and give the result its unit

error: `not` does not apply to `Quantity[f64, km]`
 --> main.byn:9:11
  |
9 |     print(not d, ~d, u.km + u.m, -u.km, u.km < u.m)
  |           ^^^^^ not an operation on units
  = note: a quantity takes `-` and `+`; a unit's own value takes neither

error: `~` does not apply to `Quantity[f64, km]`
 --> main.byn:9:18
  |
9 |     print(not d, ~d, u.km + u.m, -u.km, u.km < u.m)
  |                  ^^ not an operation on units
  = note: a quantity takes `-` and `+`; a unit's own value takes neither

error: `+` does not combine `Unit[km]` and `Unit[m]`
 --> main.byn:9:22
  |
9 |     print(not d, ~d, u.km + u.m, -u.km, u.km < u.m)
  |                      ^^^^^^^^^^ not an operation on units
  = note: units multiply and divide, and take a power the compiler knows; quantities of one kind add, subtract and compare

error: `-` does not apply to `Unit[km]`
 --> main.byn:9:34
  |
9 |     print(not d, ~d, u.km + u.m, -u.km, u.km < u.m)
  |                                  ^^^^^ not an operation on units
  = note: a quantity takes `-` and `+`; a unit's own value takes neither

error: `<` cannot compare `Unit[km]` and `Unit[m]`
 --> main.byn:9:45
  |
9 |     print(not d, ~d, u.km + u.m, -u.km, u.km < u.m)
  |                                             ^^^^^^ not two quantities
  = note: two quantities of one kind compare, and two units with `==` or `!=`"
    );
}

/// An integer times a unit is a quantity of floats, as in `AstroPy`; a quantity type that names an
/// integer type is an error.
#[test]
fn quantity_values_are_floats() {
    let program = r"
import units as u


def main():
    count = 3
    print(count * u.km)
    print(Array([1, 2]) * u.km)
    wide: Quantity[i64, u.km] = 2.0 * u.km
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: a quantity's values are floats, found `i64`
 --> main.byn:8:11
  |
8 |     wide: Quantity[i64, u.km] = 2.0 * u.km
  |           ^^^^^^^^^^^^^^^^^^^ not a float type
  = note: `f64`, `f32`, or an `Array` or `Fixed` of either"
    );
}

/// A unit's power is a whole number or a simple fraction the compiler can compute.
#[test]
fn a_power_is_known_when_compiling() {
    let program = r"
import units as u


def main():
    n = 2
    side = 3.0 * u.m
    print(side ** n, side ** 0.37, u.m ** n)
    print(side ** 2, side ** 0.5, (side ** 3) ** (1 / 3))
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: a unit's power is a number the compiler knows
 --> main.byn:7:19
  |
7 |     print(side ** n, side ** 0.37, u.m ** n)
  |                   ^ not such a power
  = note: a literal or a `Final`, whole or a simple fraction: `2`, `-1`, `0.5`

error: a unit's power is a number the compiler knows
 --> main.byn:7:30
  |
7 |     print(side ** n, side ** 0.37, u.m ** n)
  |                              ^^^^ not such a power
  = note: a literal or a `Final`, whole or a simple fraction: `2`, `-1`, `0.5`

error: a unit's power is a number the compiler knows
 --> main.byn:7:43
  |
7 |     print(side ** n, side ** 0.37, u.m ** n)
  |                                           ^ not such a power
  = note: a literal or a `Final`, whole or a simple fraction: `2`, `-1`, `0.5`"
    );
}

/// `Quantity[...]` takes a unit, or a number type and a unit, and the unit is a constant
/// expression.
#[test]
fn the_quantity_type_takes_a_unit() {
    let program = r"
import units as u


def main():
    a: Quantity = 1.0 * u.m
    b: Quantity[u.m, u.s, u.kg] = 1.0 * u.m
    c: Quantity[f64] = 1.0 * u.m
    d: Quantity[1000.0 * u.m] = 1.0 * u.km
    e: Quantity[f32, u.m ** 0.37] = 1.0 * u.m
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r#"error: `Quantity` takes a unit, or a number type and a unit
 --> main.byn:5:8
  |
5 |     a: Quantity = 1.0 * u.m
  |        ^^^^^^^^ wrong type arguments
  = note: for example `Quantity[u.km / u.s]` or `Quantity[f32, u.km]`

error: `Quantity` takes a unit, or a number type and a unit
 --> main.byn:6:8
  |
6 |     b: Quantity[u.m, u.s, u.kg] = 1.0 * u.m
  |        ^^^^^^^^^^^^^^^^^^^^^^^^ wrong type arguments
  = note: for example `Quantity[u.km / u.s]` or `Quantity[f32, u.km]`

error: expected a unit
 --> main.byn:7:17
  |
7 |     c: Quantity[f64] = 1.0 * u.m
  |                 ^^^ not a unit
  = note: a unit is a constant such as `u.km`, or a product such as `u.km / u.s`

error: a number times a unit is a quantity, not a unit
 --> main.byn:8:17
  |
8 |     d: Quantity[1000.0 * u.m] = 1.0 * u.km
  |                 ^^^^^^^^^^^^ not a unit
  = note: name a scaled unit with `def_unit("furlong", 201.168 * u.m)`

error: a unit's power is a whole number or a simple fraction
 --> main.byn:9:29
  |
9 |     e: Quantity[f32, u.m ** 0.37] = 1.0 * u.m
  |                             ^^^^ not such a power
  = note: for example `u.m ** 2` or `u.Hz ** 0.5`"#
    );
}

/// `def_unit` names a unit: a base unit by its name alone, any other by what it stands for. A
/// number times a unit outside `def_unit` is a quantity, which a module-level constant may
/// be (roadmap 3.35.2), so `height` is clean.
#[test]
fn units_are_defined_at_module_level() {
    let program = r#"
m: Final = def_unit("m")
furlong: Final = def_unit("furlong", 201.168 * m)
smoot: Final = def_unit("smoot")
nameless: Final = def_unit(m)
empty: Final = def_unit("empty", 3.0)
extra: Final = def_unit("extra", m, m)
height: Final = 1.7 * m
huge: Final = def_unit("huge", 1.0e200 * m) ** 2


def main():
    print(5.0 * furlong, (1.0 * furlong).to(m))
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r#"error: a unit of a new kind is not built yet
 --> main.byn:3:16
  |
3 | smoot: Final = def_unit("smoot")
  |                ^^^^^^^^^^^^^^^^^ not built yet
  = note: say what it stands for: `def_unit("furlong", 201.168 * u.m)`

error: `def_unit` takes the unit's name first, as a string
 --> main.byn:4:19
  |
4 | nameless: Final = def_unit(m)
  |                   ^^^^^^^^^^^ no name
  = note: for example `def_unit("furlong", 201.168 * u.m)`

error: `def_unit` takes the unit the name stands for
 --> main.byn:5:34
  |
5 | empty: Final = def_unit("empty", 3.0)
  |                                  ^^^ not a unit
  = note: for example `def_unit("furlong", 201.168 * u.m)`

error: `def_unit` takes a name and the unit it stands for
 --> main.byn:6:16
  |
6 | extra: Final = def_unit("extra", m, m)
  |                ^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments

error: this unit cannot be computed
 --> main.byn:8:15
  |
8 | huge: Final = def_unit("huge", 1.0e200 * m) ** 2
  |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ out of range
  = note: a unit's scale is a finite number other than zero, and its powers stay below 128"#
    );
}

/// A quantity constant is not a plain number in another constant expression, converts only
/// to an annotated unit of its own kind, and is not a number type's value (roadmap 3.35.2).
#[test]
fn quantity_constants_keep_their_unit() {
    let program = r"
import units as u

D: Final = 2.0 * u.km
A: Final = D + 1.0
C: Final[Quantity[u.s]] = 3.0 * u.km
E: Final[f64] = 3.0 * u.km


def main():
    print(D)
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `D` has a unit, so it is not a plain number
 --> main.byn:4:12
  |
4 | A: Final = D + 1.0
  |            ^ used in a constant expression
  = note: a constant expression with a unit is built with `*`, `/` and `**`

error: `km` and `s` are different kinds of unit
 --> main.byn:5:27
  |
5 | C: Final[Quantity[u.s]] = 3.0 * u.km
  |                           ^^^^^^^^^^ cannot be converted

error: this quantity is not of type `f64`
 --> main.byn:6:17
  |
6 | E: Final[f64] = 3.0 * u.km
  |                 ^^^^^^^^^^ wrong type for the constant"
    );
}

/// A reshape or a transpose of a quantity's array is a view of it, as of a plain array
/// (roadmap 1.9.983, Neon's issue #1228): the checker did not look through `Quantity`, so a
/// view passed beside the `Owned` array it shares was read after the callee freed it.
#[test]
fn a_view_of_a_quantity_is_a_view() {
    let program = r"
import units as u


def free_it(a: Owned[Quantity[Array[f64, 2], u.m]]):
    print(a[0, 0])


def read_after(a: Owned[Quantity[Array[f64, 2], u.m]], b: Quantity[Array[f64, 2], u.m]):
    free_it(a)
    print(b[0, 0])


def main():
    q = Array([[1.0, 2.0], [3.0, 4.0]]) * u.m
    read_after(q, q.reshape(2, 2))
    p = Array([[1.0, 2.0], [3.0, 4.0]]) * u.m
    read_after(p, p.T)
";
    assert_eq!(
        check(program),
        "\
error: `q` is moved by this call and also passed to it
  --> main.byn:16:19
   |
16 |     read_after(q, q.reshape(2, 2))
   |                   ^^^^^^^^^^^^^^^ `q.reshape(2, 2)` shares its elements with `q`
  ::: main.byn:16:16
   |
16 |     read_after(q, q.reshape(2, 2))
   |                - `q` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `q.reshape(2, 2).copy()`

error: `p` is moved by this call and also passed to it
  --> main.byn:18:19
   |
18 |     read_after(p, p.T)
   |                   ^^^ `p.T` shares its elements with `p`
  ::: main.byn:18:16
   |
18 |     read_after(p, p.T)
   |                - `p` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `p.T.copy()`"
    );
}

/// A generic function that changes its argument needs it in the same unit. A converted copy would
/// take the change and be dropped, so the caller's value would silently stay as it was.
#[test]
fn a_generic_call_changes_only_the_unit_it_names() {
    let program = r"
import units as u


def reset[T](d: InOut[Quantity[u.pc]], seed: T):
    d = 5.0 * u.pc


def main():
    k = 2.0 * u.kpc
    reset(k, 1)
    p = 2.0 * u.pc
    reset(p, 1)
";
    assert_eq!(
        check(program),
        "\
error: `d` is changed by the call, so it must have type `Quantity[f64, pc]`, found `Quantity[f64, kpc]`
  --> main.byn:11:11
   |
11 |     reset(k, 1)
   |           ^ type `Quantity[f64, kpc]`
   = note: the function may give it any `Quantity[f64, pc]`; declare the variable with that type: `k: Quantity[f64, pc]`"
    );
}

/// `to` on one of the library's classes that hold a quantity, an `Angle` or a `TimeDelta`, is
/// checked as the quantity's own is, and a program's class with a `quantity` property does not get
/// it (roadmap 4.2.18.18).
#[test]
fn the_library_s_angles_and_intervals_convert_as_their_quantities() {
    let program = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import Angle
from astrobaryon.time import TimeDelta


class Beam(Struct):
    width: f64

    @property
    def quantity(self) -> Quantity[u.deg]:
        return self.width * u.deg


def main() -> Raises[None, ValueError]:
    a = Angle(1.0, "deg")
    print(a.to(u.s))
    print(TimeDelta(1.0).to_value(u.deg))
    print(Beam(1.0).to(u.arcsec))
    print(a.to())
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `deg` and `s` are different kinds of unit
  --> main.byn:16:11
   |
16 |     print(a.to(u.s))
   |           ^^^^^^^^^ cannot be converted
   = note: `deg` reduces to `0.017453292519943295 rad` and `s` to `s`

error: `d` and `deg` are different kinds of unit
  --> main.byn:17:11
   |
17 |     print(TimeDelta(1.0).to_value(u.deg))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ cannot be converted
   = note: `d` reduces to `86400 s` and `deg` to `0.017453292519943295 rad`

error: `Beam` has no field or method `to`
  --> main.byn:18:11
   |
18 |     print(Beam(1.0).to(u.arcsec))
   |           ^^^^^^^^^^^^ not defined on this struct

error: `to` takes the unit to convert to
  --> main.byn:19:11
   |
19 |     print(a.to())
   |           ^^^^^^ not one unit
   = note: for example `distance.to(u.m)`"
    );
}

/// A library class that keeps a unit takes one by itself for its `unit`; another parameter and a
/// program's own function do not, whatever the parameter is called (decision 0078, point 8).
#[test]
fn a_unit_by_itself_goes_only_to_the_unit_of_a_library_class() {
    let program = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import Angle, SkyCoord


def named(unit: str) -> None:
    print(unit)


def main() -> Raises[None, ValueError]:
    print(Angle(1.0, u.deg), SkyCoord(1.5, 2.0, unit=(u.hourangle, u.deg)))
    named(u.deg)
    print(SkyCoord(1.0, 2.0, frame=u.deg, unit="deg"))
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r#"error: `unit` has type `str`, found `Unit[deg]`
  --> main.byn:11:11
   |
11 |     named(u.deg)
   |           ^^^^^ type `Unit[deg]`

error: no overload of `SkyCoord` takes these arguments
  --> main.byn:12:11
   |
12 |     print(SkyCoord(1.0, 2.0, frame=u.deg, unit="deg"))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
   = note: `frame` takes `str` or `BarycentricMeanEcliptic | BarycentricTrueEcliptic | FK5 | Galactic | ICRS | Supergalactic | FK4 | FK4NoETerms` or `SkyOffsetFrame` or 11 more, found `Unit[deg]`"#
    );
}

/// A list beside a unit holds numbers and has one length at each depth, and only `*` and
/// `list / unit` make an array of it (decision 0112).
#[test]
fn a_list_beside_a_unit_holds_numbers() {
    let program = r#"
import units as u


def main():
    names = ["a"]
    print(names * u.m, [1.0, None] * u.m, [True] * u.m)
    print([[1, 2], [3]] * u.m, [] * u.m)
    print(u.m / [1, 2], [1, 2] * (3.0 * u.m), (1, 2) * u.m)
    xs = [1.0, 2.0]
    xs *= u.m
    print([1, 2] * 2, xs)
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: a list beside a unit holds numbers, found `str`
 --> main.byn:6:11
  |
6 |     print(names * u.m, [1.0, None] * u.m, [True] * u.m)
  |           ^^^^^ not a list of numbers

error: a list beside a unit holds numbers, found `None`
 --> main.byn:6:24
  |
6 |     print(names * u.m, [1.0, None] * u.m, [True] * u.m)
  |                        ^^^^^^^^^^^ not a list of numbers
  = note: write a missing number as `nan`, from `math`

error: a list beside a unit holds numbers, found `bool`
 --> main.byn:6:43
  |
6 |     print(names * u.m, [1.0, None] * u.m, [True] * u.m)
  |                                           ^^^^^^ not a list of numbers

error: the lists that make an array must all have the same length at each depth: this one has 1 item, the first at its depth has 2
 --> main.byn:7:20
  |
7 |     print([[1, 2], [3]] * u.m, [] * u.m)
  |                    ^^^ expected 2 items
  = note: `NumPy` raises `ValueError` for a ragged list when the program runs; Baryon checks the shape when it compiles

error: an empty list needs its type written
 --> main.byn:7:32
  |
7 |     print([[1, 2], [3]] * u.m, [] * u.m)
  |                                ^^ the item type is unknown
  = note: for example `values: list[f64] = []`

error: `/` does not combine `Unit[m]` and `list[f64]`
 --> main.byn:8:11
  |
8 |     print(u.m / [1, 2], [1, 2] * (3.0 * u.m), (1, 2) * u.m)
  |           ^^^^^^^^^^^^ not an operation on units
  = note: units multiply and divide, and take a power the compiler knows; quantities of one kind add, subtract and compare

error: `*` does not combine `list[i64]` and `Quantity[f64, m]`
 --> main.byn:8:25
  |
8 |     print(u.m / [1, 2], [1, 2] * (3.0 * u.m), (1, 2) * u.m)
  |                         ^^^^^^^^^^^^^^^^^^^^ not an operation on units
  = note: units multiply and divide, and take a power the compiler knows; quantities of one kind add, subtract and compare

error: `*` does not combine `tuple[i64, i64]` and `Unit[m]`
 --> main.byn:8:47
  |
8 |     print(u.m / [1, 2], [1, 2] * (3.0 * u.m), (1, 2) * u.m)
  |                                               ^^^^^^^^^^^^ not an operation on units
  = note: units multiply and divide, and take a power the compiler knows; quantities of one kind add, subtract and compare

error: `*=` gives `Quantity[Array[f64, 1], m]`, but the target has type `list[f64]`
  --> main.byn:10:5
   |
10 |     xs *= u.m
   |     ^^^^^^^^^ would change the target's type
   = note: a variable keeps one type for its whole scope; convert the value, or use a new name"
    );
}

/// `Quantity(value, unit)` and `def_unit(name, unit)` in a function (roadmap 3.35.3) say what they
/// take: a number, a quantity of the unit's kind or a list of either, never a unit's text alone or a
/// list of texts, and a unit made of constants.
#[test]
fn a_quantity_or_a_unit_that_cannot_be_made_is_reported() {
    let program = r#"
import units as u


def main():
    n = 3.0
    print(Quantity(1.0, 2.0))
    print(Quantity())
    print(Quantity("m / s"))
    print(Quantity(["a", "b"], u.m))
    print(Quantity(2.0 * u.km, u.s))
    print(def_unit("smoot"))
    print(def_unit("odd", n * u.m))
    print(def_unit("odd", 3.0))
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r#"error: `Quantity` takes a unit, found `f64`
 --> main.byn:6:25
  |
6 |     print(Quantity(1.0, 2.0))
  |                         ^^^ not a unit
  = note: for example `Quantity(5.0, u.km)`

error: `Quantity` takes a value and its unit
 --> main.byn:7:11
  |
7 |     print(Quantity())
  |           ^^^^^^^^^^ wrong arguments
  = note: for example `Quantity(5.0, u.km)`, which is `5.0 * u.km`

error: `m / s` is not a number and a unit
 --> main.byn:8:20
  |
8 |     print(Quantity("m / s"))
  |                    ^^^^^^^ no number at its start
  = note: for example `u.Quantity("15 m / s")`, which is `15.0 * u.m / u.s`

error: a list beside a unit holds numbers, found `str`
 --> main.byn:9:20
  |
9 |     print(Quantity(["a", "b"], u.m))
  |                    ^^^^^^^^^^ not a list of numbers

error: `km` and `s` are different kinds of unit
  --> main.byn:10:11
   |
10 |     print(Quantity(2.0 * u.km, u.s))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^ cannot be converted
   = note: `km` reduces to `1000 m` and `s` to `s`

error: a unit of a new kind is not built yet
  --> main.byn:11:11
   |
11 |     print(def_unit("smoot"))
   |           ^^^^^^^^^^^^^^^^^ not built yet
   = note: say what it stands for: `def_unit("furlong", 201.168 * u.m)`

error: `n` is not a constant
  --> main.byn:12:27
   |
12 |     print(def_unit("odd", n * u.m))
   |                           ^ used in a constant expression

error: `def_unit` takes the unit the name stands for
  --> main.byn:12:27
   |
12 |     print(def_unit("odd", n * u.m))
   |                           ^^^^^^^ not a unit
   = note: for example `def_unit("furlong", 201.168 * u.m)`

error: `def_unit` takes the unit the name stands for
  --> main.byn:13:27
   |
13 |     print(def_unit("odd", 3.0))
   |                           ^^^ not a unit
   = note: for example `def_unit("furlong", 201.168 * u.m)`"#
    );
}

/// A list given to `Quantity` holds numbers, or quantities of one kind, and the units of
/// `decompose(bases=...)` measure each base unit there is (roadmap 3.35.14).
#[test]
fn a_list_of_quantities_and_base_units_say_what_they_hold() {
    let program = r"
import units as u


def main():
    print(Quantity([1 * u.m, 2 * u.s]))
    print(Quantity([1 * u.m, 2.0]))
    print(Quantity([1 * u.m], u.s))
    print((1 * u.m / u.s).decompose(bases=[u.km]))
    print((1 * u.m).decompose(bases=[u.m / u.s]))
    print((1 * u.m).decompose(bases=u.m))
    print((1 * u.m).decompose(base=[u.m]))
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `s` and `m` are different kinds of unit
 --> main.byn:5:30
  |
5 |     print(Quantity([1 * u.m, 2 * u.s]))
  |                              ^^^^^^^ cannot be converted
  = note: `s` reduces to `s` and `m` to `m`

error: a list of quantities holds quantities, found `f64`
 --> main.byn:6:30
  |
6 |     print(Quantity([1 * u.m, 2.0]))
  |                              ^^^ no unit
  = note: give the number its unit, such as `2.0 * u.m`

error: `m` and `s` are different kinds of unit
 --> main.byn:7:11
  |
7 |     print(Quantity([1 * u.m], u.s))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^ cannot be converted
  = note: `m` reduces to `m` and `s` to `s`

error: `m / s` has `s` in it, which none of `bases` measures
 --> main.byn:8:43
  |
8 |     print((1 * u.m / u.s).decompose(bases=[u.km]))
  |                                           ^^^^^^ a base unit is missing
  = note: add a unit of its kind, such as `u.s`

error: `m / s` is not a unit of one base kind
 --> main.byn:9:38
  |
9 |     print((1 * u.m).decompose(bases=[u.m / u.s]))
  |                                      ^^^^^^^^^ made of several
  = note: each of `bases` is a unit of length, mass, time, current, temperature, amount, light or angle, such as `u.cm`

error: `bases` is a list of units, written out
  --> main.byn:10:37
   |
10 |     print((1 * u.m).decompose(bases=u.m))
   |                                     ^^^ not such a list
   = note: for example `bases=[u.cm, u.g, u.s]` or `bases=u.cgs.bases`

error: `decompose` takes the units to write a value in, `bases`
  --> main.byn:11:11
   |
11 |     print((1 * u.m).decompose(base=[u.m]))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `q.decompose(bases=[u.cm, u.g, u.s])`"
    );
}

/// `find_equivalent_units` takes `include_prefix_units` alone, written out as `True` or `False`
/// (roadmap 3.35.16).
#[test]
fn units_of_one_kind_take_one_argument() {
    let program = r"
import units as u


def main():
    print(u.m.find_equivalent_units(units=[u.m]))
    prefixed = 1 < 2
    print(u.m.find_equivalent_units(include_prefix_units=prefixed))
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `find_equivalent_units` takes only `include_prefix_units`, `True` or `False`
 --> main.byn:5:11
  |
5 |     print(u.m.find_equivalent_units(units=[u.m]))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `u.m.find_equivalent_units(include_prefix_units=True)`

error: `find_equivalent_units` takes only `include_prefix_units`, `True` or `False`
 --> main.byn:7:11
  |
7 |     print(u.m.find_equivalent_units(include_prefix_units=prefixed))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `u.m.find_equivalent_units(include_prefix_units=True)`"
    );
}
