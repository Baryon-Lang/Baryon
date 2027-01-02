//! Checking `Array.arange`, `Array.linspace` and `a.astype(dtype)` (roadmap 1.14.7), end to
//! end: programs that misuse them go through the parser, the syntax check, the resolver and the
//! checker, and the rendered diagnostics are compared in full.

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

/// The calls the reference shows check with no diagnostic, and each result has the type
/// `NumPy` gives: whole numbers an `Array[int, 1]`, floats and `linspace` an `Array[f64, 1]`,
/// and `astype` the rank of its array.
#[test]
fn ranges_and_conversions_check() {
    let program = r"
def main() -> None:
    n = 3
    whole: Array[int, 1] = Array.arange(n)
    stepped: Array[int, 1] = Array.arange(1, 10, step=2)
    floats: Array[f64, 1] = Array.arange(0.0, 1.0, 0.1)
    points: Array[f64, 1] = Array.linspace(0, n, num=7, endpoint=False)
    single: Array[f32, 1] = floats.astype(f32)
    grid: Array[i32, 2] = Array.zeros((2, 2)).astype(dtype=i32)
    flags: Array[u8, 1] = (whole > 1).astype(u8)
    print(len(whole) + len(stepped) + len(points) + len(single) + len(grid) + len(flags))
";
    assert_eq!(check_one(program), "");
}

/// `astype` takes one number type, and says what it does not convert: to `bool`, to a type
/// that is not a number, a complex number to a real one, and elements that are not numbers.
#[test]
fn astype_says_what_it_cannot_convert() {
    let program = r"
class Point(Struct, Copy):
    x: f64


def main() -> None:
    a = Array([1.5, 2.5])
    z = a.astype(complex128)
    print(a.astype())
    print(a.astype(int, f32))
    print(a.astype(bool))
    print(a.astype(str))
    print(z.astype(f64))
    print(Array.zeros(2, Point).astype(f64))
";
    assert_eq!(
        check_one(program),
        "\
error: `astype` takes one type, the type of the new array's elements
 --> main.byn:8:11
  |
8 |     print(a.astype())
  |           ^^^^^^^^^^ wrong arguments
  = note: for example `a.astype(f32)` or `a.astype(int)`

error: `astype` takes one type, the type of the new array's elements
 --> main.byn:9:11
  |
9 |     print(a.astype(int, f32))
  |           ^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `a.astype(f32)` or `a.astype(int)`

error: `astype` cannot convert to `bool` yet
  --> main.byn:10:11
   |
10 |     print(a.astype(bool))
   |           ^^^^^^^^^^^^^^ not converted
   = note: compare instead: `a != 0` is an array of `bool`

error: `astype` cannot convert to `str`
  --> main.byn:11:11
   |
11 |     print(a.astype(str))
   |           ^^^^^^^^^^^^^ not converted
   = note: the type is a number type, such as `f32`, `int` or `complex128`

error: `astype` cannot convert complex numbers to real ones
  --> main.byn:12:11
   |
12 |     print(z.astype(f64))
   |           ^^^^^^^^^^^^^ not converted
   = note: a complex number has two parts; pick what the real number is in a loop, such as `z.real` or `abs(z)`

error: `astype` cannot convert elements of type `Point`
  --> main.byn:13:11
   |
13 |     print(Array.zeros(2, Point).astype(f64))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not converted
   = note: it converts arrays of numbers and of `bool`"
    );
}

/// `arange` of a whole number and a float mixed fits no overload, and the error lists them;
/// a `Fixed` array has no `astype`.
#[test]
fn mixed_arguments_and_fixed_arrays_are_errors() {
    let program = r"
Vec3 = Fixed[f64, (3,)]


def main() -> None:
    n = 3
    print(Array.arange(0, n, 0.5))
    print(Vec3(1.0, 2.0, 3.0).astype(int))
";
    assert_eq!(
        check_one(program),
        "\
error: no overload of `Array.arange` takes these arguments
 --> main.byn:6:11
  |
6 |     print(Array.arange(0, n, 0.5))
  |           ^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
  = note: with the other arguments, `step` takes `i64`, found `f64`; the overloads are `def arange(stop: int) -> Array[int, 1]`, `def arange(start: int, stop: int, step: int = 1) -> Array[int, 1]`, `def arange(stop: f64) -> Array[f64, 1]`, `def arange(start: f64, stop: f64, step: f64 = 1.0) -> Array[f64, 1]`

error: `Fixed[f64, (3,)]` has no method `astype` taking these arguments
 --> main.byn:7:11
  |
7 |     print(Vec3(1.0, 2.0, 3.0).astype(int))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not defined
  = note: version 0 defines `copy`, `sum`, `prod`, `min`, `max`, `mean`, `var`, `std`, `dot`, `round`, `reshape`, `transpose` and `fill`"
    );
}
