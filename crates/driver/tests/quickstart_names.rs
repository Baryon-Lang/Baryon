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

/// Choosing columns, pairs and by a table of positions says how each is written along the first
/// axis.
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
        r"error: `Array[i64, 2]` cannot be indexed by `Array[i64, 1]`
 --> main.byn:5:11
  |
5 |     print(a[i, :], a[:, j], a[i, j], a[i, 2])
  |           ^^^^^^^ not a choice of elements
  = note: rows are chosen with one index: `a[i]`

error: `Array[i64, 2]` cannot be indexed by `Array[i64, 1]`
 --> main.byn:5:20
  |
5 |     print(a[i, :], a[:, j], a[i, j], a[i, 2])
  |                    ^^^^^^^ not a choice of elements
  = note: columns are the rows of the transpose: `a.T[j].T`

error: `Array[i64, 2]` cannot be indexed by `Array[i64, 1]`
 --> main.byn:5:29
  |
5 |     print(a[i, :], a[:, j], a[i, j], a[i, 2])
  |                             ^^^^^^^ not a choice of elements
  = note: read one element for each pair: `Array([a[r, c] for r, c in zip(i, j)])`

error: `Array[i64, 2]` cannot be indexed by `Array[i64, 1]`
 --> main.byn:5:38
  |
5 |     print(a[i, :], a[:, j], a[i, j], a[i, 2])
  |                                      ^^^^^^^ not a choice of elements
  = note: choose the rows first: `a[i][:, 2]`

error: `Array[i64, 2]` cannot be indexed by `Array[bool, 1]`
 --> main.byn:7:11
  |
7 |     print(a[keep, :], a[:, Array([True, False, True])], a[keep, j])
  |           ^^^^^^^^^^ not a choice of elements
  = note: rows are chosen with one index: `a[keep]`

error: `Array[i64, 2]` cannot be indexed by `Array[bool, 1]`
 --> main.byn:7:23
  |
7 |     print(a[keep, :], a[:, Array([True, False, True])], a[keep, j])
  |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not a choice of elements
  = note: columns are the rows of the transpose: `a.T[Array([True, False, True])].T`

error: `Array[i64, 2]` cannot be indexed by `Array[bool, 1]`
 --> main.byn:7:57
  |
7 |     print(a[keep, :], a[:, Array([True, False, True])], a[keep, j])
  |                                                         ^^^^^^^^^^ not a choice of elements
  = note: read one element for each pair: `Array([a[r, c] for r, c in zip(keep.nonzero()[0], j)])`

error: `Array[i64, 1]` cannot be indexed by `Array[i64, 2]`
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

/// A store through arrays of positions is a loop, since a choice along the first axis is a new
/// array, which a store would leave the matrix without.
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
    a[table] = 3
    v[table] = 3
    a[i, j], n = 1, 2
    a[i, :] = 4
    a[[0, 1], j] = 4
";
    let pairs = "store in a loop, `for r, c in zip(i, j):`, with `a[r, c]` as the target";
    assert_eq!(
        notes(program),
        [
            pairs,
            pairs,
            "store in a loop, `for c in j:`, with `a[:, c]` as the target",
            "store in a loop, `for r in i:`, with `a[r, 2]` as the target",
            "store in a loop, `for r in keep.nonzero()[0]:`, with `a[r, 1:3]` as the target",
            "store in a loop, `for k in table.flatten():`, with `a[k, :]` as the target",
            "store in a loop, `for k in table.flatten():`, with `v[k]` as the target",
            pairs,
            "rows are chosen with one index: `a[i]`",
            "store in a loop, `for r, c in zip([0, 1], j):`, with `a[r, c]` as the target",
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
    let general = "an `Array` takes one array: a mask of `bool`s of its shape, `a[a > 0.0]`, or \
                   a rank-1 mask or `i64` positions choosing along its first axis, `a[order]`";
    assert_eq!(
        notes(program),
        [
            "columns are the rows of the transpose: `(a + a).T[i].T`",
            "choose the rows first: `(a + a)[i][:, 1:3]`",
            "read one element for each pair: `Array([(-a)[r, c] for r, c in zip(i, i)])`",
            "choose with the positions in one row, then give the result its shape: \
             `a[(table + 0).flatten()].copy().reshape(...)`",
            "read one element for each pair: \
             `Array([a[r, c] for r, c in zip((i > 0).nonzero()[0], i)])`",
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
