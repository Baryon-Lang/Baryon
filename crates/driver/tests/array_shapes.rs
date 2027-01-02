//! Checking `a.ndim`, `a.flatten()`, `a.transpose()`, `Array.vstack` and `Array.hstack` (roadmap
//! 1.14.30), end to end: programs that misuse them go through the parser, the syntax check, the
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

/// A transpose cannot be kept, as `a.T` cannot; an axis named twice, an order of elements, an axis
/// for `vstack`, arrays that are not written out and arrays of two ranks are each refused with
/// what to write.
#[test]
fn shapes_say_what_they_take() {
    let program = r#"
def main() -> None:
    a = Array([[1, 2]])
    kept = a.transpose()
    print(a.transpose((1, 1)), a.flatten("F"))
    print(Array.vstack((a, a), axis=1), Array.hstack(a))
    print(Array.hstack((a, a[0, :])), Array([1]).transpose())
    pair = (a.copy(), a.copy())
    print(Array.concatenate(pair), a.ndims)
"#;
    assert_eq!(
        check_one(program),
        r#"error: a view of an array cannot be kept
 --> main.byn:3:12
  |
3 |     kept = a.transpose()
  |            ^^^^^^^^^^^^^ a view of the array's memory
  = note: a view can be passed to a call or assigned to, but to keep it, copy it: `a.transpose().copy()`

error: axis 1 is named twice
 --> main.byn:4:27
  |
4 |     print(a.transpose((1, 1)), a.flatten("F"))
  |                           ^ named before
  = note: `transpose` names each axis once, in the new order

error: `flatten` takes no arguments
 --> main.byn:4:32
  |
4 |     print(a.transpose((1, 1)), a.flatten("F"))
  |                                ^^^^^^^^^^^^^^ arguments given
  = note: it reads the elements row by row, `NumPy`'s `order="C"`; for column by column, flatten the transpose: `m.T.flatten()`

error: `Array.vstack` takes the arrays to join, in one list or tuple
 --> main.byn:5:11
  |
5 |     print(Array.vstack((a, a), axis=1), Array.hstack(a))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.vstack([a, b])`; it takes no axis

error: `Array.hstack` takes a list of arrays to join, found `Array[i64, 2]`
 --> main.byn:5:41
  |
5 |     print(Array.vstack((a, a), axis=1), Array.hstack(a))
  |                                         ^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.hstack([a, b])`; it takes no axis

error: `Array.hstack` joins arrays of one rank: this array has rank 1, the first has rank 2
 --> main.byn:6:28
  |
6 |     print(Array.hstack((a, a[0, :])), Array([1]).transpose())
  |                            ^^^^^^^ another rank
  = note: `NumPy` raises `ValueError` there too; `Array.stack` adds an axis, and `m[0, :]` takes a row of a matrix; `column_stack` joins columns and matrices, and `vstack` rows and matrices

error: a transpose takes an array of two or more dimensions, found `Array[i64, 1]`
 --> main.byn:6:39
  |
6 |     print(Array.hstack((a, a[0, :])), Array([1]).transpose())
  |                                       ^^^^^^^^^^^^^^^^^^^^^^ one dimension
  = note: an array of one dimension is its own transpose; `v[:, None]` is a column

error: `Array.concatenate` takes a list of arrays to join, found `tuple[Array[i64, 2], Array[i64, 2]]`
 --> main.byn:8:11
  |
8 |     print(Array.concatenate(pair), a.ndims)
  |           ^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `Array.concatenate([a, b])` or `Array.concatenate([a, b], axis=1)`

error: `Array[i64, 2]` has no attribute `ndims`
 --> main.byn:8:36
  |
8 |     print(Array.concatenate(pair), a.ndims)
  |                                    ^^^^^^^ not defined
  = note: an array has `shape`, `size`, `ndim` and, at rank 2, `T`"#
    );
}
