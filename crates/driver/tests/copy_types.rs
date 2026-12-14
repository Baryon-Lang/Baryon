//! Copy types (card 100, roadmap 1.9.149 and 1.9.150): a struct declared `Copy` is copied by
//! its bits, so each field must be a copy type, and a type parameter is a copy type only when
//! its bound is `Copy`, `Number` or `Float`. A generic struct declared `Copy` is a copy type for
//! the type arguments that make every field one, and moves for the rest (card 177, decision
//! 0090, roadmap 1.7.34). Before, `class Named(Struct, Copy): name: str`
//! and an unbounded `T` standing for a `str` gave one buffer two owners, freed twice.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A `str`, a list and an array in a `Copy` struct, and a list of a type parameter, are each an
/// error at the field, as no type argument makes them copy types; numbers, tuples and optionals
/// of them, `Fixed` arrays, other `Copy` structs, a parameter bounded by `Number` and an
/// unbounded parameter check clean.
#[test]
fn a_copy_struct_holds_only_copy_types() {
    let program = r"
class Named(Struct, Copy):
    name: str
    xs: list[f64]
    a: Array[f64, 1]


class Box[T](Struct, Copy):
    v: T
    pair: tuple[T, f64] | None
    items: list[T]


class Fine[T: Number](Struct, Copy):
    v: T
    pair: tuple[f64, i64]
    maybe: f64 | None
    f: Fixed[f64, (3,)]
    inner: Point


class Point(Struct, Copy):
    x: f64


def main():
    print(Point(1.0).x)
";
    assert_eq!(check_one(program), COPY_FIELDS);
}

/// What [`a_copy_struct_holds_only_copy_types`] reports.
const COPY_FIELDS: &str = r"error: `Named` is declared `Copy`, but its field `name` has type `str`, which is not a copy type
 --> main.byn:2:11
  |
2 |     name: str
  |           ^^^ not a copy type
  = note: remove `Copy`; the struct then moves, and `.copy()` is written where a second one is wanted

error: `Named` is declared `Copy`, but its field `xs` has type `list[f64]`, which is not a copy type
 --> main.byn:3:9
  |
3 |     xs: list[f64]
  |         ^^^^^^^^^ not a copy type
  = note: remove `Copy`; the struct then moves, and `.copy()` is written where a second one is wanted

error: `Named` is declared `Copy`, but its field `a` has type `Array[f64, 1]`, which is not a copy type
 --> main.byn:4:8
  |
4 |     a: Array[f64, 1]
  |        ^^^^^^^^^^^^^ not a copy type
  = note: remove `Copy`; the struct then moves, and `.copy()` is written where a second one is wanted

error: `Box` is declared `Copy`, but its field `items` has type `list[T]`, which is not a copy type
  --> main.byn:10:12
   |
10 |     items: list[T]
   |            ^^^^^^^ not a copy type
   = note: remove `Copy`; the struct then moves, and `.copy()` is written where a second one is wanted";

/// An unbounded type parameter passed where `Copy` is needed, or used as an array's element,
/// is an error; one bounded by `Number` is a copy type.
#[test]
fn an_unbounded_type_parameter_is_not_a_copy_type() {
    let program = r"
def keep[T: Copy](x: T) -> T:
    y = x
    return y


def outer[U](x: U) -> U:
    return keep(x)


def wrap[T](xs: list[T]) -> Array[T, 1]:
    return Array(xs)


def fine[T: Number](xs: list[T]) -> Array[T, 1]:
    return Array(xs)


def main():
    print(fine([1.0, 2.0]))
";
    assert_eq!(check_one(program), UNBOUNDED);
}

/// What [`an_unbounded_type_parameter_is_not_a_copy_type`] reports.
const UNBOUNDED: &str = r"error: `keep` needs `T` to be a `Copy`, found `U`
 --> main.byn:7:12
  |
7 |     return keep(x)
  |            ^^^^^^^ bound not satisfied

error: an array's elements must be a copy type, found `T`
  --> main.byn:10:35
   |
10 | def wrap[T](xs: list[T]) -> Array[T, 1]:
   |                                   ^ not a copy type
   = note: a type parameter is a copy type only when bounded by `Copy`, `Number` or `Float`: `[T: Copy]`

error: an array's elements must be a copy type, found `T`
  --> main.byn:11:18
   |
11 |     return Array(xs)
   |                  ^^ not a copy type";

/// A `Copy` bound takes every copy type the reference lists: a tuple of copy types, nested or
/// holding a `Copy` struct, and an optional of one (issue #930). A tuple or an optional that
/// holds a `str` or a list is still refused at the call.
#[test]
fn a_copy_bound_takes_tuples_and_optionals_of_copy_types() {
    let program = r#"
class Point(Struct, Copy):
    x: f64


def dup[T: Copy](x: T) -> tuple[T, T]:
    y = x
    return (x, y)


def main():
    maybe: i64 | None = 4
    print(dup((1, 2.5)), dup(maybe), dup(((Point(1.0), 2), maybe)))
    named: str | None = "x"
    print(dup((1, "a")), dup(named), dup(([1], 2)))
"#;
    assert_eq!(check_one(program), COPY_BOUND);
}

/// What [`a_copy_bound_takes_tuples_and_optionals_of_copy_types`] reports.
const COPY_BOUND: &str = r#"error: `dup` needs `T` to be a `Copy`, found `tuple[i64, str]`
  --> main.byn:14:11
   |
14 |     print(dup((1, "a")), dup(named), dup(([1], 2)))
   |           ^^^^^^^^^^^^^ bound not satisfied

error: `dup` needs `T` to be a `Copy`, found `str | None`
  --> main.byn:14:26
   |
14 |     print(dup((1, "a")), dup(named), dup(([1], 2)))
   |                          ^^^^^^^^^^ bound not satisfied

error: `dup` needs `T` to be a `Copy`, found `tuple[list[i64], i64]`
  --> main.byn:14:38
   |
14 |     print(dup((1, "a")), dup(named), dup(([1], 2)))
   |                                      ^^^^^^^^^^^^^ bound not satisfied"#;

/// A generic `Copy` struct copies for type arguments that make every field a copy type and
/// moves for the rest: `Slot[f64]` is used again after `b = a`, `Slot[str]` is not, and only the
/// first may be an array's element. Inside a generic function it copies when its parameter is
/// bounded by `Copy`, and moves otherwise.
#[test]
fn a_generic_copy_struct_copies_for_copy_arguments() {
    let program = r#"
class Slot[V](Struct, Copy):
    value: V
    weight: f64


def again[V: Copy](x: Slot[V]) -> Slot[V]:
    y = x
    return x


def moved[V](x: Owned[Slot[V]]) -> Slot[V]:
    y = x
    return x


def main():
    a = Slot(1.0, 2.0)
    b = a
    print(a.value, b.value)
    s = Slot("text", 1.0)
    t = s
    print(s.value, t.value)
    numbers = Array([Slot(1.0, 2.0)])
    texts = Array([Slot("a", 1.0)])
"#;
    assert_eq!(check_one(program), GENERIC);
}

/// What [`a_generic_copy_struct_copies_for_copy_arguments`] reports.
const GENERIC: &str = r#"error: `x` was moved
  --> main.byn:13:12
   |
13 |     return x
   |            ^ read after the move
  ::: main.byn:12:9
   |
12 |     y = x
   |         - `x` moved here
   = note: a copy of `Slot[V]` is not built yet, as `.copy()` on a struct is not; restructure so the value has one owner

error: `s` was moved
  --> main.byn:22:11
   |
22 |     print(s.value, t.value)
   |           ^ read after the move
  ::: main.byn:21:9
   |
21 |     t = s
   |         - `s` moved here
   = note: a copy of `Slot[str]` is not built yet, as `.copy()` on a struct is not; restructure so the value has one owner

error: an array's elements must be a copy type, found `Slot[str]`
  --> main.byn:24:19
   |
24 |     texts = Array([Slot("a", 1.0)])
   |                   ^^^^^^^^^^^^^^^^ not a copy type"#;
