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
/// bound on whole numbers gives floats, and `nonzero` gives a tuple of one array of positions.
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
    print(a, b, c, d, e, f, g)
";
    assert_eq!(check_one(program), "");
}

/// Wrong arguments, a bound or a number of places of the wrong type, `nonzero` past one
/// dimension, and elements the methods do not take are each reported where they are.
#[test]
fn numpy_method_mistakes_are_reported() {
    let program = r#"
def main() -> None:
    a = Array([1.0, 2.0])
    grid = Array([[1, 0], [0, 1]])
    print(a.clip(0.0, low=1.0))
    print(a.clip(0.0, "high"))
    print(a.round(1.5))
    print(a.round(places=2))
    print(grid.nonzero())
    print(a.nonzero(1))
    print(Array([True]).clip(0, 1))
    print(Array([1j]).round(2))
"#;
    assert_eq!(
        check_one(program),
        "\
error: `clip` takes a lowest and a highest value, by position or as `min=` and `max=`
 --> main.byn:4:11
  |
4 |     print(a.clip(0.0, low=1.0))
  |           ^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `a.clip(0.0, 1.0)`, `a.clip(None, 1.0)` or `a.clip(min=0.0)`

error: a bound of `clip` is a whole number or a float, found `str`
 --> main.byn:5:23
  |
5 |     print(a.clip(0.0, \"high\"))
  |                       ^^^^^^ not a number

error: expected `i64`, found `f64`
 --> main.byn:6:19
  |
6 |     print(a.round(1.5))
  |                   ^^^ the decimal places are `i64`

error: `round` takes one whole number, the decimal places to keep
 --> main.byn:7:11
  |
7 |     print(a.round(places=2))
  |           ^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `a.round(2)`, or `a.round(-1)` for tens

error: `nonzero` is built for one dimension only, found `Array[i64, 2]`
 --> main.byn:8:11
  |
8 |     print(grid.nonzero())
  |           ^^^^^^^^^^^^^^ not rank 1
  = note: loop over the rows and call `nonzero` on each

error: `nonzero` takes no arguments
 --> main.byn:9:11
  |
9 |     print(a.nonzero(1))
  |           ^^^^^^^^^^^^ wrong arguments

error: `clip` needs whole numbers or floats, found `Array[bool, 1]`
  --> main.byn:10:11
   |
10 |     print(Array([True]).clip(0, 1))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^ not numbers
   = note: `clip` and `round` take arrays of whole numbers or floats, and `nonzero` those and arrays of `bool`s

error: `round` needs whole numbers or floats, found `Array[complex128, 1]`
  --> main.byn:11:11
   |
11 |     print(Array([1j]).round(2))
   |           ^^^^^^^^^^^^^^^^^^^^ not numbers
   = note: `clip` and `round` take arrays of whole numbers or floats, and `nonzero` those and arrays of `bool`s"
    );
}
