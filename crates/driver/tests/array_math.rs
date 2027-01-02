//! End-to-end tests of the `math` functions and `abs` on arrays (decision 0073): what the
//! checker accepts and reports, and the one whole-array expression lowering writes for a call.

use driver::Session;

/// The diagnostics of `program`, after its first newline, rendered and joined by blank lines;
/// empty when it checks.
fn check(program: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", program.strip_prefix('\n').unwrap_or(program))
    {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The IR text of the function `name` in `program`, after its first newline, or its rendered
/// diagnostics.
fn lower(program: &str, name: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", program.strip_prefix('\n').unwrap_or(program))
    {
        return error.to_string();
    }
    let mut errors = session.check();
    if errors.is_empty() {
        match session.mir(name) {
            None => return format!("no function `{name}`"),
            Some(Ok(text)) => return text,
            Some(Err(found)) => errors = found,
        }
    }
    errors
        .iter()
        .map(|error| diagnostics::render(error, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Each call is a node of the expression it stands in, so the whole right-hand side is one
/// tree and no array is built for the call: `sin` is a call on each element, `floor` gives an
/// `int` from the `f64` its callee returns, `isnan(x)` is `not fabs(x) <= inf`, and `log(a,
/// 2.0)` divides two logarithms, broadcast against `hypot` of a rank-2 array and a vector.
#[test]
fn calls_on_arrays_are_nodes_of_one_expression() {
    let program = r"
from math import sin, floor, isnan, log, hypot


def wave(a: Array[f64, 1]) -> Array[f64, 1]:
    return 2.0 * sin(a) + 1.0


def whole(a: Array[f64, 1]) -> Array[int, 1]:
    return floor(a) + 1


def missing(a: Array[f64, 1]) -> Array[bool, 1]:
    return isnan(a)


def ratio(a: Array[f64, 1], b: Array[f64, 2]) -> Array[f64, 2]:
    return log(a, 2.0) * hypot(b, a)
";
    let lowered: Vec<String> = ["wave", "whole", "missing", "ratio"]
        .iter()
        .map(|name| lower(program, name))
        .collect();
    assert_eq!(
        lowered,
        [
            "\
fn(_1: Array[f64, 1]) -> Array[f64, 1] {
    let _0: Array[f64, 1]; // return
    let _1: Array[f64, 1]; // parameter a

    bb0: {
        _0 = elementwise Add(Multiply(2.0_f64, each math.sin(copy _1)), 1.0_f64);
        return;
    }
}
",
            "\
fn(_1: Array[f64, 1]) -> Array[i64, 1] {
    let _0: Array[i64, 1]; // return
    let _1: Array[f64, 1]; // parameter a

    bb0: {
        _0 = elementwise Add(each math.floor(copy _1), 1_i64);
        return;
    }
}
",
            "\
fn(_1: Array[f64, 1]) -> Array[bool, 1] {
    let _0: Array[bool, 1]; // return
    let _1: Array[f64, 1]; // parameter a

    bb0: {
        _0 = elementwise Not(LessEqual(each math.fabs(copy _1), inf_f64));
        return;
    }
}
",
            "\
fn(_1: Array[f64, 1], _2: Array[f64, 2]) -> Array[f64, 2] {
    let _0: Array[f64, 2]; // return
    let _1: Array[f64, 1]; // parameter a
    let _2: Array[f64, 2]; // parameter b

    bb0: {
        _0 = elementwise Multiply(Divide(each math.log(copy _1), each math.log(2.0_f64)), \
each math.hypot(copy _2, copy _1));
        return;
    }
}
",
        ]
    );
}

/// A call keeps the element type one element gives, `f32` stays `f32` and `int` becomes
/// `f64`, and a `Fixed` argument gives a `Fixed` result. `floor` gives `int`s, `Fixed` shapes
/// that do not broadcast and an `f32` array mixed with an `f64` one are reported as for `+`,
/// and `fma` does not take arrays yet.
#[test]
fn calls_on_arrays_are_typed_element_by_element() {
    let clean = r"
from math import sin, sqrt, floor, hypot, isfinite

Row = Fixed[f64, (3,)]
Grid = Fixed[f64, (2, 3)]


def clean(a: Array[f32, 1], n: Array[int, 2], v: Row, g: Grid):
    s: Array[f32, 1] = sin(a)
    r: Array[f64, 2] = sqrt(n)
    w: Fixed[int, (3,)] = floor(v)
    h: Grid = hypot(g, v)
    f: Array[bool, 2] = isfinite(n)
";
    assert_eq!(check(clean), "");
    let mistakes = r"
from math import floor, hypot, fma

Row = Fixed[f64, (3,)]
Pair = Fixed[f64, (2,)]


def mistakes(a: Array[f32, 1], v: Row):
    w: Row = floor(v)
    x = hypot(Row.zeros(), Pair.zeros())
    y = hypot(a, v)
    z = fma(a, a, a)
";
    assert_eq!(
        check(mistakes),
        "\
error: expected `Fixed[f64, (3,)]`, found `Fixed[i64, (3,)]`
 --> main.byn:8:14
  |
8 |     w: Row = floor(v)
  |              ^^^^^^^^ the annotation says `Fixed[f64, (3,)]`

error: `hypot` cannot combine `Fixed[f64, (3,)]` and `Fixed[f64, (2,)]`
 --> main.byn:9:9
  |
9 |     x = hypot(Row.zeros(), Pair.zeros())
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ shapes do not match
  = note: two `Fixed` arrays combine when, in each dimension counted from the last, their \
lengths are equal or one of them is 1

error: `hypot` cannot mix `f32` and `f64`
  --> main.byn:10:9
   |
10 |     y = hypot(a, v)
   |         ^^^^^^^^^^^ different number types
   = note: convert one side so both are the same type, such as `f64(x)`

error: `fma` does not take arrays yet
  --> main.byn:11:9
   |
11 |     z = fma(a, a, a)
   |         ^^^^^^^^^^^^ an array argument
   = note: call `fma` on each element in a loop"
    );
}

/// A library file of the test's own, under `<std>/`, whose `@elementwise` marks each break one
/// rule: `Raises`, a parameter that is not a number, a type parameter and a default value.
const MARKS: &str = r"
@elementwise
def failing(x: f64) -> Raises[f64, ValueError]:
    return x


@elementwise
def text(x: str) -> f64:
    return 1.0


@elementwise
def generic[T: Float](x: T) -> T:
    return x


@elementwise
def defaulted(x: f64, y: f64 = 1.0) -> f64:
    return x
";

/// `@elementwise` in the library: each mark that does not fit is reported at its decorator, a
/// mark in a program's own file is an error, and a call of a marked function keeps the rules
/// of arrays: a `Fixed` array and an `Array` do not combine, and each element must have the
/// parameter's type, so an `int` array does not fit an `f64` parameter, as an `int` does not.
#[test]
fn elementwise_marks_are_checked() {
    let program = r"
from special import expit, xlogy

Row = Fixed[f64, (3,)]


@elementwise
def mine(x: f64) -> f64:
    return x


def wave(a: Array[f64, 1], v: Row, g: Array[f64, 2]):
    s: Row = expit(v)
    t: Array[f64, 2] = xlogy(g, a)
    u = xlogy(v, a)
    w = expit(Array([1, 2]))
";
    let mut session = Session::new();
    let files = [("<std>/elementwise_test.byn", MARKS), ("main.byn", program)];
    for (path, text) in files {
        let added = session.add_file(path, text.strip_prefix('\n').unwrap_or(text));
        assert!(added.is_ok(), "{path} was not added");
    }
    let rendered: Vec<String> = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect();
    assert_eq!(rendered.join("\n\n"), "\
error: an `@elementwise` function cannot have `Raises`
 --> <std>/elementwise_test.byn:1:1
  |
1 | @elementwise
  | ^^^^^^^^^^^^ its signature has `Raises`
  = note: one failing element would leave the array half computed; return NaN or another value instead, as NumPy's functions do

error: an `@elementwise` function takes numbers and returns a number or a `bool`
 --> <std>/elementwise_test.byn:6:1
  |
6 | @elementwise
  | ^^^^^^^^^^^^ not a function of numbers
  = note: each parameter is an integer, float or complex number with no mode and no default

error: an `@elementwise` method or generic function is not built yet
  --> <std>/elementwise_test.byn:11:1
   |
11 | @elementwise
   | ^^^^^^^^^^^^ a method or a generic function
   = note: mark a function of concrete number types at the top level of the module

error: an `@elementwise` function takes numbers and returns a number or a `bool`
  --> <std>/elementwise_test.byn:16:1
   |
16 | @elementwise
   | ^^^^^^^^^^^^ not a function of numbers
   = note: each parameter is an integer, float or complex number with no mode and no default

error: `xlogy` cannot combine `Fixed[f64, (3,)]` and `Array[f64, 1]`
  --> main.byn:14:9
   |
14 |     u = xlogy(v, a)
   |         ^^^^^^^^^^^ shapes do not match
   = note: an `Array` and a `Fixed` array do not combine

error: `x` has type `f64`, found `Array[i64, 1]`
  --> main.byn:15:15
   |
15 |     w = expit(Array([1, 2]))
   |               ^^^^^^^^^^^^^ type `Array[i64, 1]`

error: `@elementwise` is for the standard library
 --> main.byn:6:1
  |
6 | @elementwise
  | ^^^^^^^^^^^^ a function of a program's own
  = note: apply a function to each element with a loop, or call a `math` function, which takes arrays");
}

/// A call of an `@elementwise` library function is a node of the expression it stands in, as a
/// `math` function is, calling the function on each element: `2.0 * expit(g) + 1.0` is one
/// tree, and `xlogy(g, a)` broadcasts a vector against a matrix.
#[test]
fn elementwise_calls_are_nodes_of_one_expression() {
    let program = r"
from special import expit, xlogy


def wave(a: Array[f64, 1], g: Array[f64, 2]) -> Array[f64, 2]:
    return 2.0 * expit(g) + xlogy(g, a)
";
    assert_eq!(
        lower(program, "wave"),
        "\
fn(_1: Array[f64, 1], _2: Array[f64, 2]) -> Array[f64, 2] {
    let _0: Array[f64, 2]; // return
    let _1: Array[f64, 1]; // parameter a
    let _2: Array[f64, 2]; // parameter g

    bb0: {
        _0 = elementwise Add(Multiply(2.0_f64, each expit(copy _2)), each xlogy(copy _2, copy _1));
        return;
    }
}
"
    );
}

/// An overloaded function marked `@elementwise` is chosen by the elements of its arrays, real or
/// complex, and the error for elements neither takes shows the overloads without the mark.
#[test]
fn an_overload_is_chosen_by_the_elements_of_an_array() {
    let clean = r"
from special import jv


def clean(x: Array[f64, 2], z: Array[complex128, 1], orders: Array[f64, 1]):
    real: Array[f64, 2] = jv(0, x)
    mixed: Array[f64, 2] = jv(orders, x)
    turned: Array[complex128, 1] = jv(0.5, z)
    one: f64 = jv(1.0, 2.0)
";
    assert_eq!(check(clean), "");
    let whole = r"
from special import jv


def whole(n: Array[int, 1]):
    print(jv(0, n))
";
    assert_eq!(
        check(whole),
        "\
error: no overload of `jv` takes these arguments
 --> main.byn:5:11
  |
5 |     print(jv(0, n))
  |           ^^^^^^^^ no overload fits
  = note: `x` takes `f64` or `complex128`, found `Array[i64, 1]`; the overloads are `def jv(v: f64, x: f64) -> f64`, `def jv(v: f64, z: complex128) -> complex128`"
    );
}
