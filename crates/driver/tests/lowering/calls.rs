//! Lowering of calls: arguments in their parameters' types, calls inside generic bodies, and the
//! built-ins `min`, `max` and `print`.

use crate::lower;

/// An argument passed where its parameter wants an optional or another number type is converted
/// first, into a temporary when the parameter is borrowed, so the callee reads the layout it
/// expects. A value that owns memory is wrapped bit for bit into a temporary that is never
/// dropped, so its owner still frees it once (roadmap 1.9.29).
#[test]
fn arguments_take_their_parameters_type() {
    let program = r"class Particle(Struct, Copy):
    mass: f64


def f(particle: Particle | None, d: f64 | None, n: Owned[i64 | None]) -> f64:
    return 0.0


def g(values: Array[f64, 1] | None) -> f64:
    return 0.0


def caller() -> f64:
    p = Particle(2.0)
    return f(p, 1.0, 3)


def array_caller(a: Array[f64, 1]) -> f64:
    return g(a)
";
    assert_eq!(
        lower(program, "caller"),
        r"fn() -> f64 {
    let _0: f64; // return
    let _1: Particle; // p
    let _2: Particle | None;
    let _3: f64 | None;
    let _4: i64 | None;

    bb0: {
        _1 = Particle(2.0_f64);
        _2 = Particle | None(copy _1);
        _3 = f64 | None(1.0_f64);
        _4 = i64 | None(3_i64);
        _0 = call f(_2, _3, owned copy _4) -> [return: bb1];
    }

    bb1: {
        return;
    }
}
"
    );
    assert_eq!(
        lower(program, "array_caller"),
        r"fn(_1: Array[f64, 1]) -> f64 {
    let _0: f64; // return
    let _1: Array[f64, 1]; // parameter a
    let _2: Array[f64, 1] | None;

    bb0: {
        _2 = Array[f64, 1] | None(copy _1);
        _0 = call g(_2) -> [return: bb1];
    }

    bb1: {
        return;
    }
}
"
    );
}

/// A generic body keeps its type parameters: `+`, `-` and `*` on `T` are the instance's
/// arithmetic, computed into a local of type `T` that monomorphization checks for overflow
/// when `T` is an integer and then moved out of it (roadmap 1.9.75), an integer literal of type
/// `T` is the conversion `T(2)`, which each instance checks (roadmap 1.9.475, issue #1629), and
/// a call of a generic function names its type arguments. `//` depends on whether `T` is an
/// integer, so it waits, and so does `//=` (roadmap 1.9.476, issue #1630).
#[test]
fn generic_bodies_keep_their_type_parameters() {
    let program = r"def square[T: Number](x: T) -> T:
    return x * x


def twice[T: Number](x: T) -> T:
    return square(x) * 2 - x


def halve[T: Number](x: T) -> T:
    return x // 2


def cut[T: Number](value: T, by: T) -> T:
    left = value
    left //= by
    return left
";
    assert_eq!(
        lower(program, "twice"),
        r"fn(_1: T) -> T {
    let _0: T; // return
    let _1: T; // parameter x
    let _2: T;
    let _3: T;
    let _4: T;
    let _5: T;
    let _6: T;

    bb0: {
        _3 = call square[T](_1) -> [return: bb1];
    }

    bb1: {
        _4 = T(2_i64);
        _5 = Multiply(copy _3, copy _4);
        _2 = move _5;
        _6 = Subtract(copy _2, copy _1);
        _0 = move _6;
        return;
    }
}
"
    );
    assert_eq!(
        lower(program, "halve"),
        "error: lowering does not handle `//` on a type parameter yet
  --> main.byn:10:12
   |
10 |     return x // 2
   |            ^^^^^^ not lowered yet
   = note: a type parameter's value reaches this form, which waits for checking per instance \
(roadmap item 1.7.32); give the value a concrete type for now"
    );
    assert_eq!(
        lower(program, "cut"),
        "error: lowering does not handle `//=` on a type parameter yet
  --> main.byn:15:5
   |
15 |     left //= by
   |     ^^^^^^^^^^^ not lowered yet
   = note: a type parameter's value reaches this form, which waits for checking per instance \
(roadmap item 1.7.32); give the value a concrete type for now"
    );
}

/// `min` and `max` of numbers convert every argument to the result type, then keep the first
/// best value: a later argument replaces it only when strictly smaller, or larger, as in Python.
/// The inner `min`, which runs code, is computed first; the constant `0`, which runs none, is
/// converted where `max` reads it (roadmap 1.9.1135).
#[test]
fn min_and_max_keep_the_first_best_value() {
    let program = "
def clamp(x: f64, n: i64) -> f64:
    return max(0, min(x, n, 10.5))
";
    assert_eq!(
        lower(program, "clamp"),
        "\
fn(_1: f64, _2: i64) -> f64 {
    let _0: f64; // return
    let _1: f64; // parameter x
    let _2: i64; // parameter n
    let _3: f64;
    let _4: f64;
    let _5: f64;
    let _6: f64;
    let _7: bool;
    let _8: f64;
    let _9: bool;
    let _10: f64;
    let _11: f64;
    let _12: f64;
    let _13: bool;

    bb0: {
        _4 = copy _1;
        _6 = f64(copy _2);
        _5 = copy _6;
        _7 = Less(copy _5, copy _4);
        branch copy _7 -> [true: bb1, false: bb2];
    }

    bb1: {
        _4 = copy _5;
        goto -> bb2;
    }

    bb2: {
        _8 = 10.5_f64;
        _9 = Less(copy _8, copy _4);
        branch copy _9 -> [true: bb3, false: bb4];
    }

    bb3: {
        _4 = copy _8;
        goto -> bb4;
    }

    bb4: {
        _3 = copy _4;
        _11 = f64(0_i64);
        _10 = copy _11;
        _12 = copy _3;
        _13 = Greater(copy _12, copy _10);
        branch copy _13 -> [true: bb5, false: bb6];
    }

    bb5: {
        _10 = copy _12;
        goto -> bb6;
    }

    bb6: {
        _0 = copy _10;
        return;
    }
}
"
    );
}

/// An argument left out takes its parameter's default, written by the call as a constant: a
/// literal at the parameter's type, so `scale: f64 = 1` passes `1.0`, or a `Final` constant's
/// value, after the arguments passed, so `scale=3.0` is written before `tolerance`. Any other
/// default is computed by a function of its own, named by the parameter, which the call calls
/// (decision 0027).
#[test]
fn defaulted_arguments_are_constants() {
    let program = "\
TOLERANCE: Final = 1e-9


def close(a: f64, b: f64, tolerance: f64 = TOLERANCE, scale: f64 = 1) -> bool:
    return a - b <= tolerance * scale and b - a <= tolerance * scale


def check(x: f64) -> bool:
    return close(x, 1.0) and close(x, 2.0, scale=3.0)


def offset(x: f64, by: f64 = 2.0 * 3.0) -> f64:
    return x + by


def shift(x: f64) -> f64:
    return offset(x)
";
    assert_eq!(
        lower(program, "check"),
        "\
fn(_1: f64) -> bool {
    let _0: bool; // return
    let _1: f64; // parameter x
    let _2: f64;
    let _3: f64;
    let _4: f64;
    let _5: f64;
    let _6: f64;
    let _7: f64;

    bb0: {
        _2 = 1.0_f64;
        _3 = 1e-9_f64;
        _4 = 1.0_f64;
        _0 = call close(_1, _2, _3, _4) -> [return: bb1];
    }

    bb1: {
        branch copy _0 -> [true: bb2, false: bb3];
    }

    bb2: {
        _5 = 2.0_f64;
        _6 = 3.0_f64;
        _7 = 1e-9_f64;
        _0 = call close(_1, _5, _7, _6) -> [return: bb4];
    }

    bb3: {
        return;
    }

    bb4: {
        goto -> bb3;
    }
}
"
    );
    assert_eq!(
        lower(program, "shift"),
        "\
fn(_1: f64) -> f64 {
    let _0: f64; // return
    let _1: f64; // parameter x
    let _2: f64;

    bb0: {
        _2 = call by() -> [return: bb1];
    }

    bb1: {
        _0 = call offset(_1, _2) -> [return: bb2];
    }

    bb2: {
        return;
    }
}
"
    );
}

/// An `InOut` parameter with a default is reported when its argument is left out: whatever the
/// callee wrote into the default would go nowhere the caller can see.
#[test]
fn a_left_out_inout_argument_is_not_lowered() {
    let program = "\
def bump(x: InOut[f64] = 1.0):
    x += 1.0


def caller():
    bump()
";
    assert_eq!(
        lower(program, "caller"),
        "\
error: lowering does not handle leaving out an `InOut` argument yet
 --> main.byn:6:5
  |
6 |     bump()
  |     ^^^^^^ not lowered yet
  = note: the compiler lowers more of the language as roadmap item 1.9.3 continues"
    );
}

/// An argument of `print` that names a place lowering cannot reach yet, a part of a tuple at
/// an index that is not a constant, is reported once: borrowing it does not compute the value
/// again after the error.
#[test]
fn an_argument_lowering_cannot_borrow_is_reported_once() {
    let program = "
def show(k: i64):
    t = (1, 2)
    print(t[k])
";
    assert_eq!(
        lower(program, "show"),
        r"error: lowering does not handle tuple indices that are not constants yet
 --> main.byn:4:11
  |
4 |     print(t[k])
  |           ^^^^ not lowered yet
  = note: the compiler lowers more of the language as roadmap item 1.9.3 continues"
    );
}

/// `print` writes its arguments with nothing between them, so lowering passes the separator
/// between each pair and the line end after the last, as `str` constants.
#[test]
fn print_passes_its_separator_and_line_end() {
    let program = r#"
def show(x: f64):
    print("x =", x)
"#;
    assert_eq!(
        lower(program, "show"),
        r#"fn(_1: f64) -> None {
    let _0: None; // return
    let _1: f64; // parameter x
    let _2: None;

    bb0: {
        _2 = call print(owned "x =", owned " ", _1, owned "\n") -> [return: bb1];
    }

    bb1: {
        _0 = None;
        return;
    }
}
"#
    );
}

/// `min` and `max` of a list of `str`s check, since Python orders strings, but are not lowered
/// yet; nor is `sum` of an array with a start, which Python adds one element at a time and
/// `a.sum()` adds pairwise (roadmap 1.13.13).
#[test]
fn reductions_not_lowered_yet_are_errors() {
    let program = r"
def show(names: list[str], a: Array[f64, 1]):
    print(min(names), sum(a, 1.0))
";
    assert_eq!(
        lower(program, "show"),
        r"error: lowering does not handle `min` of a list whose elements are not numbers yet
 --> main.byn:3:11
  |
3 |     print(min(names), sum(a, 1.0))
  |           ^^^^^^^^^^ not lowered yet
  = note: the compiler lowers more of the language as roadmap item 1.9.3 continues

error: lowering does not handle `sum` of an array with a start yet
 --> main.byn:3:23
  |
3 |     print(min(names), sum(a, 1.0))
  |                       ^^^^^^^^^^^ not lowered yet
  = note: the compiler lowers more of the language as roadmap item 1.9.3 continues"
    );
}

/// `sorted` with `key=` and `sorted` of a list of tuples check, as Python takes them, but are not
/// lowered yet (roadmap 1.13.13).
#[test]
fn sorted_not_lowered_yet_is_an_error() {
    let program = r"
def size(x: i64) -> i64:
    return abs(x)


def show(xs: list[i64], pairs: list[tuple[i64, i64]]):
    print(sorted(xs, key=size), sorted(pairs))
";
    assert_eq!(
        lower(program, "show"),
        r"error: lowering does not handle `sorted` with `key=` yet
 --> main.byn:7:11
  |
7 |     print(sorted(xs, key=size), sorted(pairs))
  |           ^^^^^^^^^^^^^^^^^^^^ not lowered yet
  = note: the compiler lowers more of the language as roadmap item 1.9.3 continues

error: lowering does not handle `sorted` of a list of these elements yet
 --> main.byn:7:33
  |
7 |     print(sorted(xs, key=size), sorted(pairs))
  |                                 ^^^^^^^^^^^^^ not lowered yet
  = note: the compiler lowers more of the language as roadmap item 1.9.3 continues"
    );
}
