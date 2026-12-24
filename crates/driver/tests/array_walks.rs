//! Checking `a.argmax()`, `a.argmin()`, `a.cumsum()`, `a.cumprod()` and `Array.diff(a)`
//! (roadmap 1.14.9), end to end: programs that misuse them go through the parser, the syntax
//! check, the resolver and the checker, and the rendered diagnostics are compared in full.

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

/// Each result has the type `NumPy` gives, but that a running sum keeps its element type and
/// one of `bool`s is of `i64`.
#[test]
fn positions_and_running_totals_check() {
    let program = r"
def main() -> None:
    a = Array([1.5, 2.5])
    small: Array[i16, 1] = Array.zeros(3)
    where: int = a.argmax() + a.argmin()
    sums: Array[f64, 1] = a.cumsum()
    kept: Array[i16, 1] = small.cumprod()
    counted: Array[i64, 1] = (a > 2.0).cumsum()
    steps: Array[i16, 1] = Array.diff(small)
    turned: Array[complex128, 1] = a.astype(complex128).cumsum()
    print(where + len(sums) + len(kept) + len(counted) + len(steps) + len(turned))
";
    assert_eq!(check_one(program), "");
}

/// Complex numbers have no largest element, a struct has no sum, `cumsum` of a matrix is not
/// built, an axis is one the array has, and `Array.diff` takes one rank-1 array of numbers.
#[test]
fn what_they_do_not_take_is_an_error() {
    let program = r"
class Point(Struct, Copy):
    x: f64


def main() -> None:
    a = Array([1.5, 2.5])
    z = a.astype(complex128)
    g = Array.zeros((2, 2))
    print(z.argmax())
    print(Array.zeros(2, Point).cumsum())
    print(g.cumsum())
    print(a.argmax(axis=1))
    print(Array.diff(g))
    print(Array.diff(a, 2))
    print(Array.diff(a > 2.0))
";
    assert_eq!(
        check_one(program),
        "\
error: `argmax` needs elements with an order, found `Array[complex128, 1]`
 --> main.byn:9:11
  |
9 |     print(z.argmax())
  |           ^^^^^^^^^^ complex numbers

error: `cumsum` needs numbers, found `Array[Point, 1]`
  --> main.byn:10:11
   |
10 |     print(Array.zeros(2, Point).cumsum())
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not numbers

error: `Array[f64, 2]` has no method `cumsum` taking these arguments
  --> main.byn:11:11
   |
11 |     print(g.cumsum())
   |           ^^^^^^^^^^ not defined
   = note: version 0 defines `copy`, `astype`, `sum`, `prod`, `min`, `max`, `mean`, `var`, `std`, `dot`, `round`, `clip`, `reshape`, `transpose`, `flatten`, `fill`, `argmax`, `argmin`, `nonzero`, `tofile`, `tobytes` and, for one dimension, `argsort`, `unique`, `nunique`, `cumsum`, `cumprod` and `sort`, and of floats `isna`, `notna`, `dropna` and `fillna`

error: axis 1 is out of range for `Array[f64, 1]`, which has 1 axis
  --> main.byn:12:25
   |
12 |     print(a.argmax(axis=1))
   |                         ^ no such axis
   = note: an array of rank 1 has axes 0 to 0, or -1 to -1 counted from the last

error: `a` has type `Array[f64, 1]` here, found `Array[f64, 2]`
  --> main.byn:13:22
   |
13 |     print(Array.diff(g))
   |                      ^ type `Array[f64, 2]`

error: `Array.diff` takes 1 argument, found 2
  --> main.byn:14:11
   |
14 |     print(Array.diff(a, 2))
   |           ^^^^^^^^^^^^^^^^ too many arguments

error: `Array.diff` needs `T` to be a `Number`, found `bool`
  --> main.byn:15:11
   |
15 |     print(Array.diff(a > 2.0))
   |           ^^^^^^^^^^^^^^^^^^^ bound not satisfied"
    );
}

/// `Array.where` takes three values by position, a condition of `bool`s and at least one array.
#[test]
fn a_choice_that_does_not_fit_is_an_error() {
    let program = r#"
def main() -> None:
    a = Array([1.5, 2.5])
    kept: Array[f64, 1] = Array.where(a > 2.0, a, 0)
    print(Array.where(a > 2.0))
    print(Array.where(a, a, 0.0))
    print(Array.where(True, 1, 2))
    print(Array.where(a > 2.0, "high", "low"), len(kept))
"#;
    assert_eq!(check_one(program), "\
error: `Array.where` takes a condition and two values, by position
 --> main.byn:4:11
  |
4 |     print(Array.where(a > 2.0))
  |           ^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.where(a > 0.0, a, 0.0)`; the positions where a condition holds are `mask.nonzero()`

error: the condition of `Array.where` is a `bool` or an array of them, found `Array[f64, 1]`
 --> main.byn:5:23
  |
5 |     print(Array.where(a, a, 0.0))
  |                       ^ not a condition
  = note: compare first, such as `a != 0`

error: `Array.where` needs an array among its arguments
 --> main.byn:6:11
  |
6 |     print(Array.where(True, 1, 2))
  |           ^^^^^^^^^^^^^^^^^^^^^^^ three single values
  = note: between two single values, write `x if condition else y`

error: `Array.where` chooses between numbers or `bool`s, found `str` and `str`
 --> main.byn:7:11
  |
7 |     print(Array.where(a > 2.0, \"high\", \"low\"), len(kept))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not numbers");
}
