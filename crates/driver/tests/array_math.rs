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
