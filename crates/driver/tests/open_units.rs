//! What the checker says of classes and functions that leave a unit open (decision 0124, roadmap
//! 3.35.12): where a unit parameter may stand, and what cannot be done with a unit that is not
//! known. The rendered diagnostics are compared in full. Programs that build are in
//! `tests/build/open_units.rs`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// The class and the import every program here starts with.
const POSITION: &str = "from astrobaryon import units as u
from math import sin


class Pos[V, U: Unit](Struct, Copy):
    x: Quantity[V, U]
    y: Quantity[V, U]


";

/// Checks `text`, after [`POSITION`], as the `main.byn` of a package, with the standard library,
/// and returns every diagnostic, rendered and joined by blank lines.
fn check(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", format!("{POSITION}{text}")) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Inside the definition nothing is known of the unit: a conversion, a reduction, a comparison of units,
/// an angle and a plain number are errors.
#[test]
fn what_needs_the_unit_is_refused_inside() {
    let program = r#"def f[U: Unit](x: Quantity[f64, U]):
    a = x.si
    b = x.decompose()
    c = x.unit.to_string()
    d = x.unit.is_equivalent(u.m)
    e = x.to(u.m)
    g = x.unit.physical_type
    h = x.cgs
    i = x.to(U)
    j = 5.0 * U
    k = sin(x)
    l = x + 1.0
    m = x.to_string()
    n = x.unit == u.m
    o = f"{x:latex}"


def main():
    pass
"#;
    let expected = r#"error: the unit `U` is not known inside the generic definition
  --> main.byn:11:9
   |
11 |     a = x.si
   |         ^^^^ needs a known unit
   = note: the definition is compiled once for every unit; do this where the unit is known

error: the unit `U` is not known inside the generic definition
  --> main.byn:12:9
   |
12 |     b = x.decompose()
   |         ^^^^^^^^^^^^^ needs a known unit
   = note: the definition is compiled once for every unit; do this where the unit is known

error: the unit `U` is not known inside the generic definition
  --> main.byn:13:9
   |
13 |     c = x.unit.to_string()
   |         ^^^^^^^^^^^^^^^^^^ needs a known unit
   = note: the definition is compiled once for every unit; do this where the unit is known

error: the unit `U` is not known inside the generic definition
  --> main.byn:14:9
   |
14 |     d = x.unit.is_equivalent(u.m)
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^ needs a known unit
   = note: the definition is compiled once for every unit; do this where the unit is known

error: `U` and `m` are different kinds of unit
  --> main.byn:15:9
   |
15 |     e = x.to(u.m)
   |         ^^^^^^^^^ cannot be converted
   = note: a unit parameter may stand for any unit, so it converts only to itself

error: the unit `U` is not known inside the generic definition
  --> main.byn:16:9
   |
16 |     g = x.unit.physical_type
   |         ^^^^^^^^^^^^^^^^^^^^ needs a known unit
   = note: the definition is compiled once for every unit; do this where the unit is known

error: the unit `U` is not known inside the generic definition
  --> main.byn:17:9
   |
17 |     h = x.cgs
   |         ^^^^^ needs a known unit
   = note: the definition is compiled once for every unit; do this where the unit is known

error: `sin` takes an angle, not a quantity in `U`
  --> main.byn:20:13
   |
20 |     k = sin(x)
   |             ^ another kind of unit
   = note: nothing is known of the unit parameter in `U`

error: `+` cannot combine a plain number and a quantity in `U`
  --> main.byn:21:9
   |
21 |     l = x + 1.0
   |         ^^^^^^^ one side has no unit
   = note: multiply the number by a unit first, or take the quantity's number with `.value`

error: the unit `U` is not known inside the generic definition
  --> main.byn:22:9
   |
22 |     m = x.to_string()
   |         ^^^^^^^^^^^^^ needs a known unit
   = note: the definition is compiled once for every unit; do this where the unit is known

error: the unit `U` is not known inside the generic definition
  --> main.byn:23:9
   |
23 |     n = x.unit == u.m
   |         ^^^^^^^^^^^^^ needs a known unit
   = note: the definition is compiled once for every unit; do this where the unit is known

error: a unit parameter has no text inside the generic definition
  --> main.byn:24:12
   |
24 |     o = f"{x:latex}"
   |            ^ its unit is not known here
   = note: the definition is compiled once for every unit; show the value where the unit is known, outside it, or show its number with `.value` (decision 0124)"#;
    assert_eq!(check(program), expected);
}

/// The class is compiled once for all its units, so the text of a value in one is refused, also through
/// another generic function.
#[test]
fn an_open_unit_has_no_text() {
    let program = r#"def f[U: Unit](p: Pos[f64, U]):
    print(p.x)
    print(p)
    print(f"{p.x}")
    print(f"{p.x:.2f}")
    print(str(p.x))
    print(p.x.unit)
    q = p.x
    print(q)


def main():
    f(Pos(1.0 * u.km, 2.0 * u.m))
"#;
    let expected = r#"error: a unit parameter has no text inside the generic definition
  --> main.byn:11:11
   |
11 |     print(p.x)
   |           ^^^ its unit is not known here
   = note: the definition is compiled once for every unit; show the value where the unit is known, outside it, or show its number with `.value` (decision 0124)

error: a unit parameter has no text inside the generic definition
  --> main.byn:12:11
   |
12 |     print(p)
   |           ^ its unit is not known here
   = note: the definition is compiled once for every unit; show the value where the unit is known, outside it, or show its number with `.value` (decision 0124)

error: a unit parameter has no text inside the generic definition
  --> main.byn:13:14
   |
13 |     print(f"{p.x}")
   |              ^^^ its unit is not known here
   = note: the definition is compiled once for every unit; show the value where the unit is known, outside it, or show its number with `.value` (decision 0124)

error: a unit parameter has no text inside the generic definition
  --> main.byn:14:14
   |
14 |     print(f"{p.x:.2f}")
   |              ^^^ its unit is not known here
   = note: the definition is compiled once for every unit; show the value where the unit is known, outside it, or show its number with `.value` (decision 0124)

error: a unit parameter has no text inside the generic definition
  --> main.byn:15:15
   |
15 |     print(str(p.x))
   |               ^^^ its unit is not known here
   = note: the definition is compiled once for every unit; show the value where the unit is known, outside it, or show its number with `.value` (decision 0124)

error: a unit parameter has no text inside the generic definition
  --> main.byn:16:11
   |
16 |     print(p.x.unit)
   |           ^^^^^^^^ its unit is not known here
   = note: the definition is compiled once for every unit; show the value where the unit is known, outside it, or show its number with `.value` (decision 0124)

error: a unit parameter has no text inside the generic definition
  --> main.byn:18:11
   |
18 |     print(q)
   |           ^ its unit is not known here
   = note: the definition is compiled once for every unit; show the value where the unit is known, outside it, or show its number with `.value` (decision 0124)"#;
    assert_eq!(check(program), expected);
}

/// A result in another product or power than the one named is an error, and two parameters never mix.
#[test]
fn other_products_are_other_units() {
    let program =
        "def one[U: Unit, W: Unit](a: Quantity[f64, U], b: Quantity[f64, W]) -> Quantity[f64, U]:
    return a * b


def two[U: Unit, W: Unit](a: Quantity[f64, U], b: Quantity[f64, W]) -> f64:
    return a / b + 1.0


def three[U: Unit](a: Quantity[f64, U]) -> Quantity[f64, U]:
    return a ** 2


def four[U: Unit, W: Unit](a: Quantity[f64, U], b: Quantity[f64, W]) -> bool:
    return a < b


def five[U: Unit](a: Quantity[f64, U]) -> Quantity[f64, u.km]:
    return a


def six[U: Unit](a: Pos[f64, U], b: Pos[f64, u.km]) -> Pos[f64, U]:
    return b


def seven[U: Unit, W: Unit](a: Quantity[f64, U / W]) -> Quantity[f64, W / U]:
    return a


def main():
    pass
";
    let expected = "error: `U W` and `U` are different kinds of unit
  --> main.byn:11:12
   |
11 |     return a * b
   |            ^^^^^ cannot be converted
   = note: a unit parameter may stand for any unit, so it converts only to itself

error: `+` cannot combine a plain number and a quantity in `U / W`
  --> main.byn:15:12
   |
15 |     return a / b + 1.0
   |            ^^^^^^^^^^^ one side has no unit
   = note: multiply the number by a unit first, or take the quantity's number with `.value`

error: `U2` and `U` are different kinds of unit
  --> main.byn:19:12
   |
19 |     return a ** 2
   |            ^^^^^^ cannot be converted
   = note: a unit parameter may stand for any unit, so it converts only to itself

error: `W` and `U` are different kinds of unit
  --> main.byn:23:13
   |
23 |     return a < b
   |             ^^^^ cannot be converted
   = note: a unit parameter may stand for any unit, so it converts only to itself

error: `U` and `km` are different kinds of unit
  --> main.byn:27:12
   |
27 |     return a
   |            ^ cannot be converted
   = note: a unit parameter may stand for any unit, so it converts only to itself

error: expected `Pos[f64, U]`, found `Pos[f64, km]`
  --> main.byn:31:12
   |
31 |     return b
   |            ^ the function returns `Pos[f64, U]`

error: `U / W` and `W / U` are different kinds of unit
  --> main.byn:35:12
   |
35 |     return a
   |            ^ cannot be converted
   = note: a unit parameter may stand for any unit, so it converts only to itself";
    assert_eq!(check(program), expected);
}

/// A unit stands only where a unit parameter is, and a type only where a type parameter is.
#[test]
fn type_arguments_are_checked() {
    let program = "def a(p: Pos[str, u.km]):
    pass


def b(p: Pos[f64, f64]):
    pass


def c(p: Pos[u.km, u.km]):
    pass


def d[U: Unit](x: list[U], y: U):
    pass


def e[U: Unit](p: Pos[f64, U ** 2]) -> Pos[f64, 5]:
    pass


def f(p: Pos[f64, u.nothing]):
    pass

class Pair[T](Struct):
    a: T


def h[U: Unit](p: Pair[U], q: Pair[u.km]):
    pass


def i[T](p: Pos[f64, T]):
    pass


def j[U: Unit](x: Quantity[U, u.km]):
    pass


def main():
    pass
";
    let expected = "error: expected a unit
  --> main.byn:14:19
   |
14 | def b(p: Pos[f64, f64]):
   |                   ^^^ not a unit
   = note: a unit is a constant such as `u.km`, or a product such as `u.km / u.s`

error: `km` is a constant, not a type
  --> main.byn:18:14
   |
18 | def c(p: Pos[u.km, u.km]):
   |              ^^^^ expected a type

error: `U` is a unit, not a type
  --> main.byn:22:24
   |
22 | def d[U: Unit](x: list[U], y: U):
   |                        ^ expected a type
   = note: a number in that unit is a `Quantity[f64, U]`

error: `U` is a unit, not a type
  --> main.byn:22:31
   |
22 | def d[U: Unit](x: list[U], y: U):
   |                               ^ expected a type
   = note: a number in that unit is a `Quantity[f64, U]`

error: expected a unit
  --> main.byn:26:49
   |
26 | def e[U: Unit](p: Pos[f64, U ** 2]) -> Pos[f64, 5]:
   |                                                 ^ not a unit
   = note: a unit is a constant such as `u.km`, or a product such as `u.km / u.s`

error: `e` can reach its end without returning a value
  --> main.byn:26:5
   |
26 | def e[U: Unit](p: Pos[f64, U ** 2]) -> Pos[f64, 5]:
   |     ^ returns `Pos[f64, unknown]`
   = note: add a `return` at the end, or make every branch end in `return` or `raise`

error: expected a unit
  --> main.byn:30:19
   |
30 | def f(p: Pos[f64, u.nothing]):
   |                   ^^^^^^^^^ not a unit
   = note: a unit is a constant such as `u.km`, or a product such as `u.km / u.s`

error: `U` is a unit, not a type
  --> main.byn:37:24
   |
37 | def h[U: Unit](p: Pair[U], q: Pair[u.km]):
   |                        ^ expected a type
   = note: a number in that unit is a `Quantity[f64, U]`

error: `km` is a constant, not a type
  --> main.byn:37:36
   |
37 | def h[U: Unit](p: Pair[U], q: Pair[u.km]):
   |                                    ^^^^ expected a type

error: `T` stands for a type here, not for a unit
  --> main.byn:41:22
   |
41 | def i[T](p: Pos[f64, T]):
   |                      ^ not a unit
   = note: mark it where it is declared: `T: Unit`

error: `U` is a unit, not a type
  --> main.byn:45:28
   |
45 | def j[U: Unit](x: Quantity[U, u.km]):
   |                            ^ expected a type
   = note: a number in that unit is a `Quantity[f64, U]`

error: the field `x` of `Pos` is a quantity, whose values are floats, found `str`
  --> main.byn:10:10
   |
10 | def a(p: Pos[str, u.km]):
   |          ^^^^^^^^^^^^^^ not possible with these type arguments";
    assert_eq!(check(program), expected);
}

/// A position in another unit is not converted, and a call must decide each unit.
#[test]
fn another_unit_is_another_type() {
    let program = "def f(p: Pos[f64, u.pc]):
    pass


def zero[U: Unit]() -> Quantity[f64, U]:
    return 0.0 * u.km


def same[U: Unit](a: Pos[f64, U], b: Pos[f64, U]):
    pass


def main():
    p: Pos[f64, u.pc] = Pos(1.0 * u.kpc, 2.0 * u.kpc)
    f(Pos(1.0 * u.kpc, 2.0 * u.kpc))
    Pos(1.0 * u.kpc, 2.0 * u.s)
    z = zero()
    same(Pos(1.0 * u.kpc, 2.0 * u.kpc), Pos(1.0 * u.pc, 2.0 * u.pc))
    r = Pos(1.0, 2.0)
";
    let expected = "error: `km` and `U` are different kinds of unit
  --> main.byn:15:12
   |
15 |     return 0.0 * u.km
   |            ^^^^^^^^^^ cannot be converted
   = note: a unit parameter may stand for any unit, so it converts only to itself

error: expected `Pos[f64, pc]`, found `Pos[f64, kpc]`
  --> main.byn:23:25
   |
23 |     p: Pos[f64, u.pc] = Pos(1.0 * u.kpc, 2.0 * u.kpc)
   |                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `Pos[f64, pc]`
   = note: a `Pos` keeps the unit it was built in: convert its quantities with `.to(...)` and build another

error: `p` has type `Pos[f64, pc]`, found `Pos[f64, kpc]`
  --> main.byn:24:7
   |
24 |     f(Pos(1.0 * u.kpc, 2.0 * u.kpc))
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ type `Pos[f64, kpc]`
   = note: a `Pos` keeps the unit it was built in: convert its quantities with `.to(...)` and build another

error: `s` and `kpc` are different kinds of unit
  --> main.byn:25:22
   |
25 |     Pos(1.0 * u.kpc, 2.0 * u.s)
   |                      ^^^^^^^^^ cannot be converted
   = note: `s` reduces to `s` and `kpc` to `30856775814913670000 m`

error: `zero` does not say what `U` is from its arguments
  --> main.byn:26:9
   |
26 |     z = zero()
   |         ^^^^^^ type argument not found
   = note: a type argument is never written at a call; give the function a parameter whose argument fixes `U`

error: `b` has type `Pos[f64, kpc]` here, found `Pos[f64, pc]`
  --> main.byn:27:41
   |
27 |     same(Pos(1.0 * u.kpc, 2.0 * u.kpc), Pos(1.0 * u.pc, 2.0 * u.pc))
   |                                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^ type `Pos[f64, pc]`
   = note: a `Pos` keeps the unit it was built in: convert its quantities with `.to(...)` and build another

error: `x` has type `Quantity[V, U]` here, found `f64`
  --> main.byn:28:13
   |
28 |     r = Pos(1.0, 2.0)
   |             ^^^ type `f64`
   = note: give the number a unit, as in `1.0 * u.km`

error: `y` has type `Quantity[V, U]` here, found `f64`
  --> main.byn:28:18
   |
28 |     r = Pos(1.0, 2.0)
   |                  ^^^ type `f64`
   = note: give the number a unit, as in `2.0 * u.km`";
    assert_eq!(check(program), expected);
}

/// Two definitions that both exist for one type are an error on the class.
#[test]
fn receivers_that_overlap_are_refused() {
    let program = r#"class Vec[V, U: Unit](Struct):
    x: Quantity[V, U]

    def a(self: Vec[f64, U]) -> str:
        return "f64"

    def a(self: Vec[V, u.km]) -> str:
        return "km"

    def b(self: Vec[f64, U]) -> str:
        return "f64"

    def b(self: Vec[f64, u.km]) -> str:
        return "km"

    def c[W: Unit](self: Vec[f64, W]) -> str:
        return "km"


def main():
    pass
"#;
    let expected = "error: a receiver writes a type, or the class's own type parameter in its place
  --> main.byn:25:26
   |
25 |     def c[W: Unit](self: Vec[f64, W]) -> str:
   |                          ^^^^^^^^^^^ another type parameter in the receiver
   = note: write `self` alone for every type, or one type, as `self: Box[f64]` (decisions 0087 and 0124)

error: `Vec` defines `a` twice with the same parameter types
  --> main.byn:16:9
   |
16 |     def a(self: Vec[V, u.km]) -> str:
   |         ^ defined again
  ::: main.byn:13:9
   |
13 |     def a(self: Vec[f64, U]) -> str:
   |         - first here
   = note: each definition for a receiver type, and each for every type, takes different parameter types, so the compiler can pick one by its arguments (decisions 0086 and 0087)

error: `Vec` defines `b` twice with the same parameter types
  --> main.byn:22:9
   |
22 |     def b(self: Vec[f64, u.km]) -> str:
   |         ^ defined again
  ::: main.byn:19:9
   |
19 |     def b(self: Vec[f64, U]) -> str:
   |         - first here
   = note: each definition for a receiver type, and each for every type, takes different parameter types, so the compiler can pick one by its arguments (decisions 0086 and 0087)";
    assert_eq!(check(program), expected);
}

/// A power that leaves the range units are kept in is an error at the call that gives the unit.
#[test]
fn a_power_out_of_range_is_reported() {
    let program = "def p[U: Unit](a: Quantity[f64, U]) -> Quantity[f64, U ** 100]:
    return a ** 100


def main():
    print(p(1.0 * u.m))
    print(p(1.0 * u.m ** 2))
";
    let expected = "error: this unit cannot be computed
  --> main.byn:16:11
   |
16 |     print(p(1.0 * u.m ** 2))
   |           ^^^^^^^^^^^^^^^^^ out of range
   = note: a unit's scale is a finite number other than zero, and its powers stay below 128";
    assert_eq!(check(program), expected);
}
