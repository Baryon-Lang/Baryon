//! `keepdims` and tuples of axes on array reductions (roadmap 1.14.19), through every stage up
//! to the type checker: the types they give, and the mistakes the checker reports.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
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

/// `keepdims=True` gives an `Array` of the receiver's rank, along an axis or not, whose
/// elements are the reduction's: an `int` count for a sum of `bool`, a float for a mean of
/// integers. `keepdims=False` gives what the reduction gives without it, on a `Fixed` array
/// too.
#[test]
fn kept_reductions_have_the_rank_of_the_array() {
    let clean = r"
def clean(a: Array[f64, 2], v: Array[f64, 1], n: Array[i64, 3], m: Fixed[i64, (2, 3)]):
    rows: Array[f64, 2] = a.sum(axis=1, keepdims=True)
    columns: Array[f64, 2] = a.max(0, keepdims=True)
    lowest: Array[f64, 2] = a.min(keepdims=True)
    first: Array[f64, 2] = a.mean(keepdims=True, axis=-1)
    spread: Array[f64, 2] = a.std(axis=0, ddof=1, keepdims=True)
    variance: Array[f64, 2] = a.var(keepdims=True)
    one: Array[f64, 1] = v.sum(axis=0, keepdims=True)
    also: Array[f64, 1] = v.mean(keepdims=True)
    whole: Array[i64, 3] = n.sum(axis=1, keepdims=True)
    average: Array[f64, 3] = n.mean(keepdims=True)
    counts: Array[i64, 3] = (n > 2).sum(axis=2, keepdims=True)
    dropped: Array[f64, 1] = a.sum(axis=1, keepdims=False)
    total: f64 = a.sum(keepdims=False)
    middle: f64 = a.mean(keepdims=False)
    fixed: Fixed[i64, (3,)] = m.sum(axis=0, keepdims=False)
    centred: Array[f64, 2] = a - a.mean(axis=0, keepdims=True)
";
    assert_eq!(check_one(clean), "");
}

/// `keepdims` is written `True` or `False`, since the result's rank depends on it; `True` is
/// not built on a `Fixed` array; and a keyword the reduction does not take is still an error.
#[test]
fn keepdims_is_a_written_constant_on_an_array() {
    let mistakes = r"
def mistakes(a: Array[f64, 2], m: Fixed[f64, (2, 2)], keep: bool):
    b = a.sum(axis=0, keepdims=keep)
    c = a.mean(keepdims=keep)
    d = m.sum(axis=0, keepdims=True)
    e = m.std(keepdims=True)
    f = a.min(initial=1.0)
    g = a.sum(keepdims=True, keepdims=False)
    h: Array[f64, 1] = a.max(axis=1, keepdims=True)
";
    assert_eq!(
        check_one(mistakes),
        r"error: `keepdims=` is given twice
 --> main.byn:7:30
  |
7 |     g = a.sum(keepdims=True, keepdims=False)
  |                              ^^^^^^^^ given again here
  = note: a call takes each keyword once

error: `keepdims` must be written `True` or `False`
 --> main.byn:2:32
  |
2 |     b = a.sum(axis=0, keepdims=keep)
  |                                ^^^^ not `True` or `False`
  = note: the result's rank depends on `keepdims`, so the compiler must know it

error: `keepdims` must be written `True` or `False`
 --> main.byn:3:25
  |
3 |     c = a.mean(keepdims=keep)
  |                         ^^^^ not `True` or `False`
  = note: the result's rank depends on `keepdims`, so the compiler must know it

error: `keepdims=True` on `Fixed[f64, (2, 2)]` is not built
 --> main.byn:4:32
  |
4 |     d = m.sum(axis=0, keepdims=True)
  |                                ^^^^ not an `Array`
  = note: a `Fixed` array reduces without `keepdims`, or with `keepdims=False`

error: `keepdims=True` on `Fixed[f64, (2, 2)]` is not built
 --> main.byn:5:24
  |
5 |     e = m.std(keepdims=True)
  |                        ^^^^ not an `Array`
  = note: a `Fixed` array reduces without `keepdims`, or with `keepdims=False`

error: `min` takes no arguments or one axis
 --> main.byn:6:9
  |
6 |     f = a.min(initial=1.0)
  |         ^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: the axis is a constant whole number, such as `a.sum(axis=0)` or `a.max(axis=-1)` for the last

error: expected `Array[f64, 1]`, found `Array[f64, 2]`
 --> main.byn:8:24
  |
8 |     h: Array[f64, 1] = a.max(axis=1, keepdims=True)
  |                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the annotation says `Array[f64, 1]`
  = note: the array has 2 axes, and 1 is needed: `a.max(axis=1, keepdims=True).flatten()` holds all its elements in a row"
    );
}

/// A tuple of axes removes each axis it names, whatever their order, and gives one element when
/// it names them all, on an `Array` and on a `Fixed` array; with `keepdims=True` the result
/// keeps the array's rank.
#[test]
fn a_tuple_of_axes_removes_each_axis_it_names() {
    let clean = r"
LAST: Final = -1


def clean(a: Array[f64, 3], n: Array[i64, 2], m: Fixed[f64, (2, 3, 4)]):
    lines: Array[f64, 1] = a.sum(axis=(0, 2))
    also: Array[f64, 1] = a.max((2, 0))
    named: Array[f64, 1] = a.min(axis=(LAST, 1))
    planes: Array[f64, 2] = a.mean(axis=(1,))
    spread: Array[f64, 1] = a.std(axis=(0, 1), ddof=1)
    total: f64 = a.sum(axis=(0, 1, 2))
    variance: f64 = a.var(axis=(2, 0, 1))
    count: i64 = (n > 2).sum(axis=(0, 1))
    whole: i64 = n.sum(axis=(-1, -2))
    kept: Array[f64, 3] = a.sum(axis=(0, 2), keepdims=True)
    ones: Array[f64, 3] = a.mean(axis=(0, 1, 2), keepdims=True)
    fixed: Fixed[f64, (3,)] = m.sum(axis=(0, 2))
    row: Fixed[f64, (2,)] = m.var(axis=(1, 2))
    one: f64 = m.max(axis=(0, 1, 2))
";
    assert_eq!(check_one(clean), "");
}

/// A tuple of axes names each axis once and at least one, each a constant in range, and is
/// written out in the call.
#[test]
fn a_tuple_of_axes_is_written_out_and_names_each_axis_once() {
    let mistakes = r"
def mistakes(a: Array[f64, 3], k: i64, pair: tuple[i64, i64]):
    b = a.sum(axis=(0, 0))
    c = a.max(axis=(0, -3))
    d = a.sum(axis=())
    e = a.min(axis=(0, 3))
    f = a.mean(axis=(0, k))
    g = a.std(axis=pair)
    h: Array[f64, 2] = a.sum(axis=(0, 1))
";
    assert_eq!(
        check_one(mistakes),
        r"error: axis 0 is named twice
 --> main.byn:2:24
  |
2 |     b = a.sum(axis=(0, 0))
  |                        ^ named before
  = note: a tuple of axes names each axis once, as in NumPy

error: axis 0 is named twice
 --> main.byn:3:24
  |
3 |     c = a.max(axis=(0, -3))
  |                        ^^ named before
  = note: a tuple of axes names each axis once, as in NumPy

error: a tuple of axes must name an axis
 --> main.byn:4:20
  |
4 |     d = a.sum(axis=())
  |                    ^^ no axes
  = note: leave the axis out to reduce the whole array

error: axis 3 is out of range for `Array[f64, 3]`, which has 3 axes
 --> main.byn:5:24
  |
5 |     e = a.min(axis=(0, 3))
  |                        ^ no such axis
  = note: an array of rank 3 has axes 0 to 2, or -3 to -1 counted from the last

error: `k` is not a constant
 --> main.byn:6:25
  |
6 |     f = a.mean(axis=(0, k))
  |                         ^ used in a constant expression

error: expected `i64`, found `tuple[i64, i64]`
 --> main.byn:7:20
  |
7 |     g = a.std(axis=pair)
  |                    ^^^^ an axis is `i64`

error: `pair` is not a constant
 --> main.byn:7:20
  |
7 |     g = a.std(axis=pair)
  |                    ^^^^ used in a constant expression

error: expected `Array[f64, 2]`, found `Array[f64, 1]`
 --> main.byn:8:24
  |
8 |     h: Array[f64, 2] = a.sum(axis=(0, 1))
  |                        ^^^^^^^^^^^^^^^^^^ the annotation says `Array[f64, 2]`
  = note: the array has 1 axis, and 2 are needed: `a.sum(axis=(0, 1)).reshape((1, -1))` is one row, and `a.sum(axis=(0, 1)).reshape((-1, 1))` one column"
    );
}
