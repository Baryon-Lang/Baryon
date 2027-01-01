//! Checking `cumsum` and `cumprod` of a matrix or along an axis,
//! `Array.column_stack`, and `Array(...)` of arrays or tuples written out (roadmap 1.14.32), end
//! to end: the rendered diagnostics are compared in full.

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

/// A matrix gives a position for each row or column and running sums of its shape, and arrays
/// or tuples written out make an array of a rank more.
#[test]
fn axes_and_joined_arrays_check() {
    let program = r"
def main() -> None:
    m = Array([(1.5, 2.0), (3.0, 4.0)])
    whole: int = m.argmax() + m.argmin()
    columns: Array[int, 1] = m.argmax(axis=0)
    rows: Array[int, 1] = m.argmin(1)
    down: Array[f64, 2] = m.cumsum(axis=0)
    flat: Array[f64, 1] = m.cumprod()
    a = Array((1.0, 2.0))
    pair: Array[f64, 2] = Array((a, a))
    side: Array[f64, 2] = Array.column_stack((a, a))
    cube: Array[f64, 3] = Array([m, pair])
    print(whole, columns, rows, down, flat, side, cube)
";
    assert_eq!(check_one(program), r"");
}

/// `bool`s are converted first, an array of rank 3 is taken a matrix at a time, `keepdims` is
/// not a parameter, and `column_stack` takes no axis.
#[test]
fn what_axes_do_not_take_is_an_error() {
    let program = r"
def main() -> None:
    m = Array([[1, 2], [3, 4]])
    a = Array([1, 2])
    print((m > 2).cumsum(axis=0))
    print(Array.zeros((2, 2, 2, 2)).cumsum(axis=0))
    print(m.cumsum(axis=0, keepdims=True))
    print(Array.column_stack((a, a), axis=1))
";
    assert_eq!(
        check_one(program),
        r"error: `cumsum` of a matrix or along an axis takes an array of numbers of rank 1 to 3, found `Array[bool, 2]`
 --> main.byn:4:11
  |
4 |     print((m > 2).cumsum(axis=0))
  |           ^^^^^^^^^^^^^^^^^^^^^^ not built yet
  = note: convert it first: `a.astype(int).cumsum(axis=0)`

error: `cumsum` of a matrix or along an axis takes an array of numbers of rank 1 to 3, found `Array[f64, 4]`
 --> main.byn:5:11
  |
5 |     print(Array.zeros((2, 2, 2, 2)).cumsum(axis=0))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
  = note: take three dimensions of it first: `a[0, :, :, :].cumsum(axis=0)`

error: `cumsum` has no parameter `keepdims`
 --> main.byn:6:28
  |
6 |     print(m.cumsum(axis=0, keepdims=True))
  |                            ^^^^^^^^ unknown parameter

error: `Array.column_stack` takes the arrays to join, written out in a list or a tuple
 --> main.byn:7:11
  |
7 |     print(Array.column_stack((a, a), axis=1))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.column_stack([a, b])`; it takes no axis"
    );
}

/// Arrays written out in `Array(...)` have one rank and one element type, and an array on its
/// own is copied with `copy`.
#[test]
fn arrays_that_do_not_join_are_errors() {
    let program = r"
def main() -> None:
    a = Array([1.0, 2.0])
    m = Array([[1.0, 2.0]])
    n = Array([1, 2])
    print(Array((a, 1.0)))
    print(Array((a, m)))
    print(Array([a, n]))
    print(Array(a))
";
    assert_eq!(
        check_one(program),
        r"error: `Array(...)` joins arrays of numbers or `bool`s, found `f64`
 --> main.byn:5:21
  |
5 |     print(Array((a, 1.0)))
  |                     ^^^ not joined

error: `Array(...)` joins arrays of one rank: this array has rank 2, the first has rank 1
 --> main.byn:6:21
  |
6 |     print(Array((a, m)))
  |                     ^ another rank
  = note: `NumPy` raises `ValueError` there too; `Array.stack` adds an axis, and `m[0, :]` takes a row of a matrix; `column_stack` joins columns and matrices, and `vstack` rows and matrices

error: `Array(...)` joins arrays of one element type: this array is `Array[i64, 1]`, the first is `Array[f64, 1]`
 --> main.byn:7:21
  |
7 |     print(Array([a, n]))
  |                     ^ another element type
  = note: convert one first, as in `b.astype(f64)`

error: `Array(...)` takes a list, found `Array[f64, 1]`
 --> main.byn:8:17
  |
8 |     print(Array(a))
  |                 ^ not a list
  = note: a new array with the same elements is `a.copy()`"
    );
}

/// Rows written as tuples have one length and one element type, and only `Array(...)` reads a
/// tuple as a list.
#[test]
fn tuples_that_are_no_array_are_errors() {
    let program = r#"
def main() -> None:
    print(Array([(1, 2), (3,)]))
    print(Array((1, "a")))
    values: list[int] = (1, 2)
    print(values)
"#;
    assert_eq!(
        check_one(program),
        r#"error: the lists that make an array must all have the same length at each depth: this one has 1 item, the first at its depth has 2
 --> main.byn:2:26
  |
2 |     print(Array([(1, 2), (3,)]))
  |                          ^^^^ expected 2 items
  = note: `NumPy` raises `ValueError` for a ragged list when the program runs; Baryon checks the shape when it compiles

error: list items must share one type, found `i64` and `str`
 --> main.byn:3:21
  |
3 |     print(Array((1, "a")))
  |                     ^^^ a different type
  = note: a list holds values of one type; a tuple, `(1, "a")`, or a `Struct` holds different ones

error: expected `list[i64]`, found `tuple[i64, i64]`
 --> main.byn:4:25
  |
4 |     values: list[int] = (1, 2)
  |                         ^^^^^^ the annotation says `list[i64]`"#
    );
}
