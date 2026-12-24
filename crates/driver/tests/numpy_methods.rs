//! Checking `a.clip(lo, hi)`, `a.round(decimals)` and `a.nonzero()` (roadmap 1.14.12), end to
//! end: programs go through the parser, the syntax check, the resolver and the checker, and the
//! rendered diagnostics are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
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

/// Each method has the type `NumPy` gives: `clip` and `round` keep the array's type, a float
/// bound on whole numbers gives floats, and `nonzero` gives a tuple of one array of positions
/// for each dimension.
#[test]
fn numpy_methods_check() {
    let program = r"
def main() -> None:
    grid = Array.zeros((2, 3))
    counts = Array([3, 0, 7])
    a: Array[f64, 2] = grid.clip(0.0, 1)
    b: Array[i64, 1] = counts.clip(1, 5)
    c: Array[f64, 1] = counts.clip(0.5, 5)
    d: Array[f64, 2] = grid.round(2)
    e: Array[i64, 1] = counts.round(decimals=-1)
    (f,) = counts.nonzero()
    g: tuple[Array[int, 1]] = Array([True, False]).nonzero()
    (rows, columns) = grid.nonzero()
    h: tuple[Array[int, 1], Array[int, 1], Array[int, 1]] = Array.zeros((2, 2, 2)).nonzero()
    print(a, b, c, d, e, f, g, rows, columns, h)
";
    assert_eq!(check_one(program), "");
}

/// Wrong arguments, a bound or a number of places of the wrong type, and elements the methods
/// do not take are each reported where they are.
#[test]
fn numpy_method_mistakes_are_reported() {
    let program = r#"
def main() -> None:
    a = Array([1.0, 2.0])
    print(a.clip(0.0, low=1.0))
    print(a.clip(0.0, "high"))
    print(a.round(1.5))
    print(a.round(places=2))
    print(a.nonzero(1))
    print(Array([True]).clip(0, 1))
    print(Array([1j]).round(2))
"#;
    assert_eq!(
        check_one(program),
        "\
error: `clip` takes a lowest and a highest value, by position or as `min=` and `max=`
 --> main.byn:3:11
  |
3 |     print(a.clip(0.0, low=1.0))
  |           ^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `a.clip(0.0, 1.0)`, `a.clip(None, 1.0)` or `a.clip(min=0.0)`

error: a bound of `clip` is a whole number or a float, found `str`
 --> main.byn:4:23
  |
4 |     print(a.clip(0.0, \"high\"))
  |                       ^^^^^^ not a number

error: expected `i64`, found `f64`
 --> main.byn:5:19
  |\n5 |     print(a.round(1.5))\n  |                   ^^^ the decimal places are `i64`\n  = note: say how it becomes whole: `int(1.5)` drops the fraction, `round(1.5)` rounds

error: `round` takes one whole number, the decimal places to keep
 --> main.byn:6:11
  |
6 |     print(a.round(places=2))
  |           ^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `a.round(2)`, or `a.round(-1)` for tens

error: `nonzero` takes no arguments
 --> main.byn:7:11
  |
7 |     print(a.nonzero(1))
  |           ^^^^^^^^^^^^ wrong arguments

error: `clip` needs whole numbers or floats, found `Array[bool, 1]`
 --> main.byn:8:11
  |
8 |     print(Array([True]).clip(0, 1))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^ not numbers
  = note: `clip` and `round` take arrays of whole numbers or floats, and `nonzero` those and arrays of `bool`s

error: `round` needs whole numbers or floats, found `Array[complex128, 1]`
 --> main.byn:9:11
  |
9 |     print(Array([1j]).round(2))
  |           ^^^^^^^^^^^^^^^^^^^^ not numbers
  = note: `clip` and `round` take arrays of whole numbers or floats, and `nonzero` those and arrays of `bool`s"
    );
}

/// The functions whose library function the array decides (roadmap 1.14.47): `diag` makes a matrix
/// of a line and a line of a matrix, a `dtype` names the elements, and `axis=` leaves one array.
#[test]
fn numpy_functions_check() {
    let program = r"
def main() -> None:
    a = Array([1.0, 2.0])
    m: Array[f64, 2] = Array.diag(a)
    line: Array[f64, 1] = Array.diag(m)
    ones: Array[i64, 2] = Array.eye(2, dtype=int)
    counts: Array[i64, 1] = Array.zeros_like(a, dtype=int)
    down, along = Array.gradient(m)
    one: Array[f64, 2] = Array.gradient(m, axis=0)
    whole: Array[i64, 1] = Array.sign(counts)
    part: f64 = (a > 1.0).mean()
    print(line, ones, down, along, one, whole, part)
";
    assert_eq!(check_one(program), "");
}

/// A rank a function does not take, and a value for `deg` that only the running program knows, are
/// reported; a name Baryon writes another way says how.
#[test]
fn numpy_function_mistakes_are_reported() {
    let program = r"
def main(flag: bool) -> None:
    m = Array.zeros((2, 2, 2))
    print(Array.diag(m))
    print(Array.angle(Array([1j]), deg=flag))
    print(Array.diagonal(Array.eye(2)))
";
    assert_eq!(
        check_one(program),
        "\
error: `Array.diag` takes an array of rank 1 or 2, found `Array[f64, 3]`
 --> main.byn:3:11
  |
3 |     print(Array.diag(m))
  |           ^^^^^^^^^^^^^ a rank not built yet

error: `deg` is written out as `True` or `False`
 --> main.byn:4:40
  |
4 |     print(Array.angle(Array([1j]), deg=flag))
  |                                        ^^^^ not `True` or `False`
  = note: it decides what the call gives, so the compiler reads it

error: `Array` has no function `diagonal`
 --> main.byn:5:11
  |
5 |     print(Array.diagonal(Array.eye(2)))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not defined
  = note: it is `diag` here: `Array.diag(m)`"
    );
}
