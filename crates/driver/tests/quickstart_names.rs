//! What the compiler says to the lines of `NumPy`'s quickstart that are written another way here
//! (roadmap 1.14.36), end to end: the rendered diagnostics are compared in full. The code the
//! notes show is built and run in `build/quickstart_names.rs`.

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

/// Choosing by a table of positions says how it is written with the positions in one row; rows,
/// columns and pairs are chosen as `NumPy`'s quickstart writes them (roadmap 1.14.80).
#[test]
fn choices() {
    let program = r"
def main() -> None:
    a = Array([[0, 1, 2], [3, 4, 5]])
    i = Array([0, 1])
    j = Array([2, 1])
    print(a[i, :], a[:, j], a[i, j], a[i, 2])
    keep = Array([True, False])
    print(a[keep, :], a[:, Array([True, False, True])], a[keep, j])
    table = Array([[1, 0], [0, 1]])
    print(j[table], a[table])
";
    assert_eq!(
        check_one(program),
        r"error: `Array[i64, 1]` cannot be indexed by `Array[i64, 2]`
 --> main.byn:9:11
  |
9 |     print(j[table], a[table])
  |           ^^^^^^^^ not a choice of elements
  = note: choose with the positions in one row, then give the result its shape: `j[table.flatten()].copy().reshape(...)`

error: `Array[i64, 2]` cannot be indexed by `Array[i64, 2]`
 --> main.byn:9:21
  |
9 |     print(j[table], a[table])
  |                     ^^^^^^^^ not a choice of elements
  = note: choose with the positions in one row, then give the result its shape: `a[table.flatten()].copy().reshape(...)`"
    );
}

/// Every note of `program`, in order.
fn notes(program: &str) -> Vec<String> {
    check_one(program)
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("= note: "))
        .map(str::to_owned)
        .collect()
}

/// A store through a table of positions is a loop, since a choice by the positions in one row is
/// a new array, which a store would leave the matrix without.
#[test]
fn stores() {
    let program = r"
def main() -> None:
    a = Array([[0, 1, 2], [3, 4, 5]])
    v = Array.arange(6)
    i = Array([0, 1])
    j = Array([2, 1])
    keep = Array([True, False])
    table = Array([[1, 0], [0, 1]])
    a[i, j] = 7
    a[i, j] += 1
    a[:, j] = 0
    a[i, 2] = 0
    a[keep, 1:3] = 0
    a[i, :] = 4
    a[[0, 1], j] = 4
    a[table] = 3
    v[table] = 3
    a[i, j], n = 1, 2
";
    assert_eq!(
        notes(program),
        [
            "store in a loop, `for k in table.flatten():`, with `a[k, :]` as the target",
            "store in a loop, `for k in table.flatten():`, with `v[k]` as the target",
            "assign it in a statement of its own: `a[i, j] = value`",
        ]
    );
}

/// A calculation keeps its parentheses in the note, and an index no form does the work of gets
/// the general one.
#[test]
fn calculations() {
    let program = r"
def main() -> None:
    a = Array([[0, 1, 2], [3, 4, 5]])
    i = Array([0, 1])
    table = Array([[1, 0], [0, 1]])
    print((a + a)[:, i], (a + a)[i, 1:3], (-a)[i, i], a[table + 0], a[i > 0, i])
    c = Array.zeros((2, 3, 4))
    print((c + c)[0, ...], a[i, table], a[i, None])
    print(c[..., ...])
";
    let general = "an `Array` takes a mask of `bool`s of its shape, `a[a > 0.0]`, or rank-1 \
                   masks or `i64` positions, each for one dimension, `a[order]` or `a[:, order]`";
    assert_eq!(
        notes(program),
        [
            "choose with the positions in one row, then give the result its shape: \
             `a[(table + 0).flatten()].copy().reshape(...)`",
            "take a row or column with a slice: `(c + c)[0, :, :]`",
            general,
            general,
            "take a row or column with a slice, such as `a[i, :]`",
        ]
    );
}

/// `Array` given more than one value suggests a list of them only where they belong in one.
#[test]
fn several_values() {
    let program = r#"
def main() -> None:
    row = Array([1.0, 2.0])
    print(Array([1.0, 2.0], f32), Array([1, 2], float), Array(1, 2.5))
    print(Array(row, row), Array([1, 2], [3, 4]), Array("a", 2), Array([1, 2], 3), Array())
"#;
    let example = "for example `Array(values)` with `values: list[f64]`";
    assert_eq!(
        notes(program),
        [
            "convert the array it makes, `Array([1.0, 2.0]).astype(f32)`",
            "convert the array it makes, `Array([1, 2]).astype(float)`",
            "write the values as one list: `Array([1, 2.5])`",
            "write the values as one list: `Array([row, row])`",
            "write the values as one list: `Array([[1, 2], [3, 4]])`",
            example,
            example,
            example,
        ]
    );
}

/// `...`, several numbers, `NumPy`'s makers of arrays, and names Python and `NumPy` have.
#[test]
fn names() {
    let program = r"
from math import exp


def main() -> None:
    c = Array.zeros((2, 3, 4))
    print(c[1, ...], c[..., 2], Array(1, 2, 3))
    a = Array.arange(12)
    a.resize((2, 6))
    b = a.view()
    print(Array.fromfunction(4, 5), Array.ix_(a, a), a[:, newaxis], id(a))
    print(exp(a * 1j))
";
    assert_eq!(
        check_one(program),
        r"error: undefined name `newaxis`
  --> main.byn:10:59
   |
10 |     print(Array.fromfunction(4, 5), Array.ix_(a, a), a[:, newaxis], id(a))
   |                                                           ^^^^^^^ not defined in this scope
   = note: `None` adds a dimension, as `newaxis` does in NumPy: `a[:, None]`

error: undefined name `id`
  --> main.byn:10:69
   |
10 |     print(Array.fromfunction(4, 5), Array.ix_(a, a), a[:, newaxis], id(a))
   |                                                                     ^^ not defined in this scope
   = note: each value has one owner, so two names never show one array or list; `==` compares what two hold

error: `Array[f64, 3]` takes 3 indices, found 2
 --> main.byn:6:11
  |
6 |     print(c[1, ...], c[..., 2], Array(1, 2, 3))
  |           ^^^^^^^^^ one index per dimension
  = note: take a row or column with a slice: `c[1, :, :]`

error: `Array[f64, 3]` takes 3 indices, found 2
 --> main.byn:6:22
  |
6 |     print(c[1, ...], c[..., 2], Array(1, 2, 3))
  |                      ^^^^^^^^^ one index per dimension
  = note: take a row or column with a slice: `c[:, :, 2]`

error: `Array(...)` takes one list
 --> main.byn:6:33
  |
6 |     print(c[1, ...], c[..., 2], Array(1, 2, 3))
  |                                 ^^^^^^^^^^^^^^ wrong arguments
  = note: write the values as one list: `Array([1, 2, 3])`

error: `Array[i64, 1]` has no method `resize` taking these arguments
 --> main.byn:8:5
  |
8 |     a.resize((2, 6))
  |     ^^^^^^^^^^^^^^^^ not defined
  = note: an array keeps its size; for another shape make a new one: `b = a.reshape(2, 6).copy()`

error: `Array[i64, 1]` has no method `view` taking these arguments
 --> main.byn:9:9
  |
9 |     b = a.view()
  |         ^^^^^^^^ not defined
  = note: two names cannot share one array's elements: pass `a` or a slice of it to a function, or keep `a.copy()`

error: `Array` has no function `fromfunction`
  --> main.byn:10:11
   |
10 |     print(Array.fromfunction(4, 5), Array.ix_(a, a), a[:, newaxis], id(a))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^ not defined
   = note: write the function's value for each row and column: `Array([[10 * i + j for j in range(4)] for i in range(5)])`

error: `Array` has no function `ix_`
  --> main.byn:10:37
   |
10 |     print(Array.fromfunction(4, 5), Array.ix_(a, a), a[:, newaxis], id(a))
   |                                     ^^^^^^^^^^^^^^^ not defined
   = note: give each array a dimension of its own with `None`: `a[:, None] + b[None, :]`

error: `Array[i64, 1]` takes 1 index, found 2
  --> main.byn:10:54
   |
10 |     print(Array.fromfunction(4, 5), Array.ix_(a, a), a[:, newaxis], id(a))
   |                                                      ^^^^^^^^^^^^^ one index per dimension
   = note: take a row or column with a slice, such as `a[i, :]`

error: `exp` takes a real number, not `complex128`
  --> main.byn:11:15
   |
11 |     print(exp(a * 1j))
   |               ^^^^^^ not an integer or a float
   = note: with `z` complex, write `exp(z.real) * (cos(z.imag) + sin(z.imag) * 1j)`"
    );
}
