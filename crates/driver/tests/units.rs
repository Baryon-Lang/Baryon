//! Units of measure in the compiler (roadmap 3.35, decision 0078): what the checker says
//! where units combine and where they do not, and that a quantity's `value` and `unit` are
//! read-only. The rendered diagnostics are compared in full. The forms of a unit and of a
//! `Quantity` type are in `tests/unit_forms.rs`, and programs that build and run in
//! `tests/build/units.rs`.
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

/// Units multiply, divide and take powers; quantities of one kind add, compare and convert
/// where a type names a unit, in a parameter, a return type, a field and an annotation.
#[test]
fn units_combine_and_convert() {
    let program = r"
import units as u


class Star(Struct):
    distance: Quantity[u.pc]


def travel_time(distance: Quantity[u.pc], speed: Quantity[u.km / u.s]) -> Quantity[u.Myr]:
    return distance / speed


def main():
    star = Star(8.2 * u.kpc)
    span: Quantity[u.m] = 3 * u.km
    span += 5.0 * u.cm
    t = travel_time(star.distance, 220.0 * u.km / u.s)
    late = t > 1.0 * u.yr and span < 1.0 * u.kpc
    xs = Array([1.0, 2.0]) * u.km
    first: Quantity[u.m] = xs[0]
    print(t, late, first, xs.sum().to(u.m), len(xs), (2.0 * u.m) ** 2, span.to_value(u.cm))
";
    assert_eq!(check(program.strip_prefix('\n').unwrap_or(program)), "");
}

/// A length and a time do not add, compare or convert, and the message names what each unit
/// reduces to.
#[test]
fn different_kinds_do_not_mix() {
    let program = r"
import units as u


def wait(time: Quantity[u.s]) -> Quantity[u.m]:
    return time


def main():
    d = 8.2 * u.kpc
    t = 3.0 * u.yr
    print(d + t)
    print(d < t)
    print(d.to(u.s))
    print(wait(d))
    slow: Quantity[u.km / u.s] = d
    d = t
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `s` and `m` are different kinds of unit
 --> main.byn:5:12
  |
5 |     return time
  |            ^^^^ cannot be converted
  = note: `s` reduces to `s` and `m` to `m`

error: `yr` and `kpc` are different kinds of unit
  --> main.byn:11:11
   |
11 |     print(d + t)
   |           ^^^^^ cannot be converted
   = note: `yr` reduces to `31557600 s` and `kpc` to `30856775814913670000 m`

error: `yr` and `kpc` are different kinds of unit
  --> main.byn:12:12
   |
12 |     print(d < t)
   |            ^^^^ cannot be converted
   = note: `yr` reduces to `31557600 s` and `kpc` to `30856775814913670000 m`

error: `kpc` and `s` are different kinds of unit
  --> main.byn:13:11
   |
13 |     print(d.to(u.s))
   |           ^^^^^^^^^ cannot be converted
   = note: `kpc` reduces to `30856775814913670000 m` and `s` to `s`

error: `kpc` and `s` are different kinds of unit
  --> main.byn:14:16
   |
14 |     print(wait(d))
   |                ^ cannot be converted
   = note: `kpc` reduces to `30856775814913670000 m` and `s` to `s`

error: `kpc` and `km / s` are different kinds of unit
  --> main.byn:15:34
   |
15 |     slow: Quantity[u.km / u.s] = d
   |                                  ^ cannot be converted
   = note: `kpc` reduces to `30856775814913670000 m` and `km / s` to `1000 m / s`

error: `yr` and `kpc` are different kinds of unit
  --> main.byn:16:9
   |
16 |     d = t
   |         ^ cannot be converted
   = note: `yr` reduces to `31557600 s` and `kpc` to `30856775814913670000 m`"
    );
}

/// A plain number does not add to or compare with a quantity of a physical kind, and a quantity is
/// not passed where a plain number is expected.
#[test]
fn a_plain_number_needs_a_unit() {
    let program = r"
import units as u


def plain(x: f64) -> f64:
    return x


def main():
    d = 2.0 * u.km
    print(d + 1.0, 1.0 - d)
    print(d == 2.0)
    print(plain(d))
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `+` cannot combine a plain number and a quantity in `km`
  --> main.byn:10:11
   |
10 |     print(d + 1.0, 1.0 - d)
   |           ^^^^^^^ one side has no unit
   = note: multiply the number by a unit first, or take the quantity's number with `.value`

error: `-` cannot combine a plain number and a quantity in `km`
  --> main.byn:10:20
   |
10 |     print(d + 1.0, 1.0 - d)
   |                    ^^^^^^^ one side has no unit
   = note: multiply the number by a unit first, or take the quantity's number with `.value`

error: `==` cannot compare `Quantity[f64, km]` and `f64`
  --> main.byn:11:12
   |
11 |     print(d == 2.0)
   |            ^^^^^^^ not two quantities
   = note: two quantities of one kind compare, and two units with `==` or `!=`

error: `x` has type `f64`, found `Quantity[f64, km]`
  --> main.byn:12:17
   |
12 |     print(plain(d))
   |                 ^ type `Quantity[f64, km]`
   = note: `d.value` is the number alone, in `km`; `.to_value(...)` gives it in a unit you name"
    );
}

/// A variable that first held kilometres is not given metres without a conversion.
#[test]
fn a_variable_keeps_its_unit() {
    let program = r"
import units as u


def main():
    d = 2.0 * u.km
    d = 500.0 * u.m
    d = (500.0 * u.m).to(u.km)
    print(d)
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: this variable is in `km`, so it cannot hold a value in `m`
 --> main.byn:6:9
  |
6 |     d = 500.0 * u.m
  |         ^^^^^^^^^^^ in `m`
  = note: a variable keeps the unit it first held; convert the value with `.to(...)`, or declare the variable with its unit, as in `span: Quantity[u.m] = ...`"
    );
}

/// A tuple of quantities given to a parameter in other units converts item by item only when it
/// is written out there: one held in a variable keeps its units, and so does the tuple a variable
/// already holds when it is given a new one (roadmap 4.2.19.6).
#[test]
fn a_tuple_converts_only_where_it_is_written() {
    let program = r"
import units as u


def area(size: tuple[Quantity[u.m], Quantity[u.m]]) -> Quantity[u.m ** 2]:
    return size[0] * size[1]


def main():
    print(area((1.0 * u.km, 2.0 * u.m)))
    held = (1.0 * u.m, 2.0 * u.m)
    held = (1.0 * u.km, 2.0 * u.m)
    other = (1.0 * u.km, 2.0 * u.m)
    print(area(other), held)
    print(area((1.0 * u.s, 2.0 * u.m)))
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `held` has type `tuple[Quantity[f64, m], Quantity[f64, m]]`, so it cannot hold `tuple[Quantity[f64, km], Quantity[f64, m]]`
  --> main.byn:11:12
   |
11 |     held = (1.0 * u.km, 2.0 * u.m)
   |            ^^^^^^^^^^^^^^^^^^^^^^^ type `tuple[Quantity[f64, km], Quantity[f64, m]]`
   = note: a variable keeps one type for its whole scope; give this value a new name

error: `size` has type `tuple[Quantity[f64, m], Quantity[f64, m]]`, found `tuple[Quantity[f64, km], Quantity[f64, m]]`
  --> main.byn:13:16
   |
13 |     print(area(other), held)
   |                ^^^^^ type `tuple[Quantity[f64, km], Quantity[f64, m]]`

error: `size` has type `tuple[Quantity[f64, m], Quantity[f64, m]]`, found `tuple[Quantity[f64, s], Quantity[f64, m]]`
  --> main.byn:14:16
   |
14 |     print(area((1.0 * u.s, 2.0 * u.m)))
   |                ^^^^^^^^^^^^^^^^^^^^^^ type `tuple[Quantity[f64, s], Quantity[f64, m]]`"
    );
}

/// A quantity unpacked into a field or an element in another unit is an error, nested targets,
/// a value from a call and a loop's target included: the target kept its old value, and a
/// dictionary took the number as it was (issue #2093, roadmap 1.9.2100). In the target's own
/// unit, under another spelling too, it is stored.
#[test]
fn unpacking_does_not_convert_a_unit() {
    let program = |unit: &str, line: &str| {
        format!(
            r#"import units as u


class Star(Struct):
    distance: Quantity[u.km]
    maybe: Quantity[u.km] | None
    count: i64


def pair(m: Quantity[u.{unit}]) -> tuple[Quantity[u.{unit}], i64]:
    return m, 7


def main():
    k = 2.0 * u.km
    m = 3.0 * u.{unit}
    star = Star(k, None, 0)
    distances = [k, k]
    sizes = Array([2.0, 2.0]) * u.km
    named = {{"a": k}}
    {line}
        print(star.count, len(distances), sizes.value, len(named))
"#
        )
    };
    let targets = [
        ("star.distance", "star.distance, star.count = m, 7"),
        ("star.distance", "star.distance, count = pair(m)"),
        ("star.maybe", "(star.maybe, count), other = (m, 7), 8"),
        ("distances[0]", "distances[0], count = m, 7"),
        ("sizes[0]", "sizes[0], count = m, 7"),
        ("named[\"a\"]", "named[\"a\"], count = m, 7"),
        ("star.distance", "for star.distance in [m]:"),
    ];
    for (target, statement) in targets {
        let line = if statement.ends_with(':') {
            statement.to_owned()
        } else {
            format!("{statement}\n    if True:")
        };
        assert_eq!(check(&program("km", &line)), "", "{statement}");
        let column = statement.find(target).unwrap_or_default() + 5;
        let shown = statement.to_owned();
        let place = format!("{:column$}{}", "", "^".repeat(target.len()));
        assert_eq!(
            check(&program("m", &line)),
            format!(
                "error: this target is in `km`, so it cannot take a value in `m`\n  \
                 --> main.byn:21:{column}\n   |\n21 |     {shown}\n   |{place} given a value in \
                 `m`\n   = note: unpacking and a loop's target do not convert a unit: convert the \
                 value first with `.to(...)`, or give it a name and assign that to this target on \
                 its own line, which converts it to `km`"
            ),
        );
    }
}

/// An augmented assignment changes a quantity's `value` as a plain one would, so it is refused
/// too, for one number and for an array (roadmap 1.9.1008, Neon's issue #1379).
#[test]
fn value_is_not_changed_in_place() {
    let program = r"
import units as u


def main():
    q = 10.0 * u.m
    q.value += 5.0
    qa = Array([1.0, 2.0]) * u.m
    qa.value -= Array([10.0, 20.0])
    print(q, qa)
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: a quantity's `value` and `unit` cannot be assigned
 --> main.byn:6:5
  |
6 |     q.value += 5.0
  |     ^^^^^^^ read from the quantity
  = note: build a new quantity, such as `3.0 * u.km`, and assign that

error: a quantity's `value` and `unit` cannot be assigned
 --> main.byn:8:5
  |
8 |     qa.value -= Array([10.0, 20.0])
  |     ^^^^^^^^ read from the quantity
  = note: build a new quantity, such as `3.0 * u.km`, and assign that"
    );
}

/// A change to part of `q.value` or `q.to_value(unit)`, or to either through a method or a call,
/// would be lost with the copy, so it is reported, for an `Angle` too; a copy that has a name may
/// change.
#[test]
fn a_change_to_a_copy_of_the_numbers_is_reported() {
    let program = r"
import units as u
from astrobaryon.coordinates import Angle


def fill(numbers: InOut[Array[f64, 1]]):
    numbers[0] = 1.0


def grow(number: InOut[f64]):
    number += 1.0


def main():
    q = Array([1.0, 2.0]) * u.m
    q.value[0] = 9.0
    q.value[:] *= 2.0
    q.to_value(u.km)[0] = 9.0
    q.value.fill(0.0)
    fill(q.value)
    d = 3.0 * u.m
    grow(d.value)
    turn = Angle(q.value * u.deg)
    turn.to_value(u.deg)[0] = 6.0
    numbers = q.value
    numbers[0] = 9.0
    number = d.value
    number += 1.0
    q[0] = 9.0 * u.m
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `q.value` is a copy, so a change to it would be lost
  --> main.byn:15:5
   |
15 |     q.value[0] = 9.0
   |     ^^^^^^^^^^ a new value on every read
   = note: change `q` itself, with a value that has a unit, as in `q[0] = 9.0 * u.m`, or name the copy first, `value = q.value`

error: `q.value` is a copy, so a change to it would be lost
  --> main.byn:16:5
   |
16 |     q.value[:] *= 2.0
   |     ^^^^^^^^^^ a new value on every read
   = note: change `q` itself, with a value that has a unit, as in `q[0] = 9.0 * u.m`, or name the copy first, `value = q.value`

error: `q.to_value(u.km)` is a copy, so a change to it would be lost
  --> main.byn:17:5
   |
17 |     q.to_value(u.km)[0] = 9.0
   |     ^^^^^^^^^^^^^^^^^^^ a new value on every read
   = note: change `q` itself, with a value that has a unit, as in `q[0] = 9.0 * u.m`, or name the copy first, `value = q.to_value(u.km)`

error: `q.value` is a copy, so a change to it would be lost
  --> main.byn:18:5
   |
18 |     q.value.fill(0.0)
   |     ^^^^^^^ a new value on every read
   = note: change `q` itself, with a value that has a unit, as in `q[0] = 9.0 * u.m`, or name the copy first, `value = q.value`

error: `q.value` is a copy, so a change to it would be lost
  --> main.byn:19:10
   |
19 |     fill(q.value)
   |          ^^^^^^^ a new value on every read
   = note: change `q` itself, with a value that has a unit, as in `q[0] = 9.0 * u.m`, or name the copy first, `value = q.value`

error: `d.value` is a copy, so a change to it would be lost
  --> main.byn:21:10
   |
21 |     grow(d.value)
   |          ^^^^^^^ a new value on every read
   = note: name the copy first, `value = d.value`

error: `turn.to_value(u.deg)` is a copy, so a change to it would be lost
  --> main.byn:23:5
   |
23 |     turn.to_value(u.deg)[0] = 6.0
   |     ^^^^^^^^^^^^^^^^^^^^^^^ a new value on every read
   = note: name the copy first, `value = turn.to_value(u.deg)`"
    );
}

/// A quantity has `value`, `unit`, `to` and `to_value`; `value` and `unit` are not assigned, and
/// any other name is reported.
#[test]
fn value_and_unit_are_read_only() {
    let program = r"
import units as u


def main():
    d = 2.0 * u.km
    d.value = 3.0
    d.unit = u.m
    print(d.shape, d.magnitude(), u.km.name)
    print(d.to(), d.to_value(u.m, 2.0), d.to(3.0))
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: a quantity's `value` and `unit` cannot be assigned
 --> main.byn:6:5
  |
6 |     d.value = 3.0
  |     ^^^^^^^ read from the quantity
  = note: build a new quantity, such as `3.0 * u.km`, and assign that

error: a quantity's `value` and `unit` cannot be assigned
 --> main.byn:7:5
  |
7 |     d.unit = u.m
  |     ^^^^^^ read from the quantity
  = note: build a new quantity, such as `3.0 * u.km`, and assign that

error: `Quantity[f64, km]` has no attribute `shape`
 --> main.byn:8:11
  |
8 |     print(d.shape, d.magnitude(), u.km.name)
  |           ^^^^^^^ not defined on this type
  = note: a quantity has `value`, `unit`, `to(...)` and `to_value(...)`; an array's other members are reached through `.value`

error: `Quantity[f64, km]` has no method `magnitude`
 --> main.byn:8:20
  |
8 |     print(d.shape, d.magnitude(), u.km.name)
  |                    ^^^^^^^^^^^ not defined on this type
  = note: a quantity has `value`, `unit`, `to(...)` and `to_value(...)`; an array's other members are reached through `.value`

error: `Unit[km]` has no attribute `name`
 --> main.byn:8:35
  |
8 |     print(d.shape, d.magnitude(), u.km.name)
  |                                   ^^^^^^^^^ not defined on this type
  = note: a unit multiplies, divides and takes a power; it has no members

error: `to` takes the unit to convert to
 --> main.byn:9:11
  |
9 |     print(d.to(), d.to_value(u.m, 2.0), d.to(3.0))
  |           ^^^^^^ not one unit
  = note: for example `distance.to(u.m)`

error: `equivalencies=` takes the `Equivalencies` that `u.spectral()` and its kin give, not `f64`
 --> main.byn:9:35
  |
9 |     print(d.to(), d.to_value(u.m, 2.0), d.to(3.0))
  |                                   ^^^ not equivalencies

error: `to` takes the unit to convert to
 --> main.byn:9:41
  |
9 |     print(d.to(), d.to_value(u.m, 2.0), d.to(3.0))
  |                                         ^^^^^^^^^ not one unit
  = note: for example `distance.to(u.m)`"
    );
}
