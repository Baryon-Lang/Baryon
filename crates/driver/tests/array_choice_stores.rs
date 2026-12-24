//! Checking assignments to the elements a mask or positions choose (roadmap 1.14.11), end to
//! end: programs that use and misuse them go through the parser, the syntax check, the
//! resolver and the checker, and the rendered diagnostics are compared in full.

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

/// An array of the same type is assigned through a mask or positions and stays usable, a
/// slice of the array itself may be the values, and the in-place operators take a number or
/// an array, of whole numbers into floats too, as on a whole array.
#[test]
fn stores_to_chosen_elements_check() {
    let program = r"
def bump(a: InOut[Array[f64, 1]], mask: Array[bool, 1]) -> None:
    a[mask] += 0.5


def main() -> None:
    a = Array([1.0, 2.0, 3.0, 4.0])
    i = Array([1, 2, 3, 4])
    a[a > 1.5] = Array([7.0, 8.0, 9.0])
    a[[0, 1]] = a[2:]
    a[i > 2] -= a[:2]
    a[[0, 0]] *= 2
    a[a > 1.5] /= i[:3]
    i[[0]] //= 2
    i[i > 1] %= Array([2, 2, 2])
    bump(a, i > 2)
    print(a, i)
";
    assert_eq!(check_one(program), "");
}

/// The values are one number, or an array or `list` of the array's own element type: another
/// element type, in an array or a `list`, and a matrix are errors, an array with missing values
/// takes one value only, and an in-place operator that would change the element type is the
/// error it is on a whole array.
#[test]
fn what_a_choice_does_not_take_is_an_error() {
    let program = r"
def main() -> None:
    a = Array([1.0, 2.0, 3.0, 4.0])
    i = Array([1, 2])
    bids: Array[f64 | None, 1] = Array([1.0, None])
    g = Array.zeros((2, 2))
    a[a > 1.5] = i
    a[[0, 1]] = [1, 2]
    a[a > 1.5] = g
    bids[[0]] = Array([2.0])
    i[i > 1] /= 2
    i[i > 1] += 1.5
    bids[[0]] += 1.0
";
    assert_eq!(
        check_one(program),
        "\
error: the chosen elements take one `f64` or an `Array[f64, 1]`, found `Array[i64, 1]`
 --> main.byn:6:18
  |
6 |     a[a > 1.5] = i
  |                  ^ neither of them
  = note: one value sets every chosen element, `a[a < 0.0] = 0.0`; an array of the same element type gives each its own

error: the chosen elements take one `f64` or an `Array[f64, 1]`, found `list[i64]`
 --> main.byn:7:17
  |
7 |     a[[0, 1]] = [1, 2]
  |                 ^^^^^^ neither of them
  = note: one value sets every chosen element, `a[a < 0.0] = 0.0`; an array of the same element type gives each its own

error: the chosen elements take one `f64` or an `Array[f64, 1]`, found `Array[f64, 2]`
 --> main.byn:8:18
  |
8 |     a[a > 1.5] = g
  |                  ^ neither of them
  = note: one value sets every chosen element, `a[a < 0.0] = 0.0`; an array of the same element type gives each its own

error: the chosen elements take one `f64 | None`, found `Array[f64, 1]`
 --> main.byn:9:17
  |
9 |     bids[[0]] = Array([2.0])
  |                 ^^^^^^^^^^^^ not a single value
  = note: every chosen element is set to the same value, as in `a[a < 0.0] = 0.0`

error: `/=` gives `Array[f64, 1]`, but the target has type `Array[i64, 1]`
  --> main.byn:10:5
   |
10 |     i[i > 1] /= 2
   |     ^^^^^^^^^^^^^ would change the target's type
   = note: a variable keeps one type for its whole scope; convert the value, or use a new name

error: `+=` gives `Array[f64, 1]`, but the target has type `Array[i64, 1]`
  --> main.byn:11:5
   |
11 |     i[i > 1] += 1.5
   |     ^^^^^^^^^^^^^^^ would change the target's type
   = note: a variable keeps one type for its whole scope; convert the value, or use a new name

error: `+=` on anything but a variable or a column is not built for an array with missing values yet
  --> main.byn:12:5
   |
12 |     bids[[0]] += 1.0
   |     ^^^^^^^^^^^^^^^^ an array that may hold `None`
   = note: an array with missing values has `len`, `shape`, `size`, `ndim`, `print`, `values[i]`, which gives a `T | None` and can be assigned, `for` loops, slices, masks and arrays of positions, the methods `isna`, `notna`, `dropna`, `fillna`, `isin`, `copy`, `argsort`, `unique`, `nunique`, `count` and, for numbers, `sum`, `min`, `max`, `mean`, `var` and `std`, for `bool`s `sum`, `any` and `all`, for text `min` and `max`, the comparisons, and for numbers `+`, `-`, `*`, `/`, `//`, `%` and `**`, for whole numbers `&`, `|`, `^` and `~`, and for numbers a column's walks, such as `rolling`, `shift`, `rank`, `median` and `ffill`; the rest comes with roadmap item 3.24"
    );
}
