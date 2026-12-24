//! End-to-end tests of `a.T` and `a.reshape(shape)` (decision 0074): what the checker reports,
//! and the IR lowering writes for each, a place that ends in a `Transpose` or `Reshape` step.

use driver::Session;

/// The diagnostics of `program`, rendered and joined by blank lines; empty when it checks.
fn check(program: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", program) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Keeping a view, `reshape` of a parameter or a slice, a second length of `-1`, `.T` of a rank-1
/// array, five lengths and `order=` are each reported where they are written; `reshape` of a
/// new array, `a[0:1, :].copy()`, is accepted.
#[test]
fn misuses_of_views_are_reported() {
    assert_eq!(check(PROGRAM), DIAGNOSTICS);
}

/// What a tuple of names and a shape held in a variable cannot take: an array of rank 2 inside
/// another value, which gives rows only on a line of its own, an array of text, a list as a shape,
/// whose length only the running program knows, and a tuple with a part that is not an `int`
/// (roadmap 1.7.100).
#[test]
fn unpacking_and_shapes_that_do_not_fit_are_reported() {
    let found = check(
        "def main():\n    grid = Array.zeros((2, 2))\n    (a, b), n = (grid.copy(), 1)\n    c, d = Array([\"a\", \"b\"])\n    lengths = [2, 2]\n    print(grid.reshape(lengths))\n    mixed = (2, 2.0)\n    print(grid.reshape(mixed))\n",
    );
    assert_eq!(found, UNFIT);
}

/// The order of axes `transpose` takes: every axis once, each a constant of the array's, and no
/// keyword (roadmap 1.14.40).
#[test]
fn an_order_of_axes_that_does_not_fit_is_reported() {
    let found = check(
        "def main():\n    n = 2\n    c = Array.zeros((2, 3, 4))\n    print(c.transpose(1, 0))\n    print(c.transpose(0, 1, 1))\n    print(c.transpose((0, 1, 3)))\n    print(c.transpose(n, 1, 0))\n    print(c.transpose(axes=(1, 2, 0)))\n    d = c.transpose(1, 2, 0)\n",
    );
    assert_eq!(found, ORDERS);
}

/// The IR of `a.T[0, 1] = 50.0` and of `m.reshape(2, 3)` summed: the transpose is a step of
/// the place written, and the reshape asserts its lengths hold `m`'s elements before the view
/// is read.
#[test]
fn views_are_steps_of_a_place() {
    let mut session = Session::new();
    session
        .add_file(
            "main.byn",
            "def swap(a: InOut[Array[f64, 2]]):\n    a.T[0, 1] = 50.0\n\n\ndef main():\n    m = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])\n    print(m.reshape(2, 3).sum())\n",
        )
        .unwrap();
    assert!(session.check().is_empty());
    let swap = session.mir("swap").unwrap().unwrap();
    assert!(swap.contains("_1.T[_"), "{swap}");
    let main = session.mir("main").unwrap().unwrap();
    assert!(main.contains("same size: copy _"), "{main}");
    assert!(main.contains(".reshape(_"), "{main}");
}

/// The program of [`misuses_of_views_are_reported`].
const PROGRAM: &str = "def flat(a: Array[f64, 2]) -> f64:
    return a.reshape(6).sum()


def main():
    a = Array([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    b = a.T
    c = a.reshape(3, 2)
    d = a.reshape(-1, 2, -1)
    v = Array([1.0, 2.0])
    print(v.T, a[0:1, :].reshape(3), a[0:1, :].copy().reshape(3))
    print(a.reshape(1, 1, 1, 1, 6), a.reshape(3, order=\"C\"))
";

/// What the checker reports for [`PROGRAM`].
const DIAGNOSTICS: &str = "error: `reshape` of a slice, a parameter or a field is not built yet
 --> main.byn:2:12
  |
2 |     return a.reshape(6).sum()
  |            ^^^^^^^^^^^^ may not lie in memory in the new shape's order
  = note: copy it first: `a.copy().reshape(6)`

error: a view of an array cannot be kept
 --> main.byn:7:9
  |
7 |     b = a.T
  |         ^^^ a view of the array's memory
  = note: a view can be passed to a call or assigned to, but to keep it, copy it: `a.T.copy()`

error: a view of an array cannot be kept
 --> main.byn:8:9
  |
8 |     c = a.reshape(3, 2)
  |         ^^^^^^^^^^^^^^^ a view of the array's memory
  = note: `a` still holds this array, so to keep it in another shape, copy it: `a.reshape(3, 2).copy()`; only an array made in the same expression, as in `Array.arange(6).reshape(2, 3)`, needs no copy

error: only one length of `reshape` may be `-1`
 --> main.byn:9:26
  |
9 |     d = a.reshape(-1, 2, -1)
  |                          ^^ a second length to work out
  = note: `-1` is worked out from the other lengths, so write this one out

error: a transpose takes an array of two or more dimensions, found `Array[f64, 1]`
  --> main.byn:11:11
   |
11 |     print(v.T, a[0:1, :].reshape(3), a[0:1, :].copy().reshape(3))
   |           ^^^ one dimension
   = note: an array of one dimension is its own transpose; `v[:, None]` is a column

error: `reshape` of a slice, a parameter or a field is not built yet
  --> main.byn:11:16
   |
11 |     print(v.T, a[0:1, :].reshape(3), a[0:1, :].copy().reshape(3))
   |                ^^^^^^^^^^^^^^^^^^^^ may not lie in memory in the new shape's order
   = note: copy it first: `a[0:1, :].copy().reshape(3)`

error: `reshape` takes 1 to 4 lengths, found 5
  --> main.byn:12:11
   |
12 |     print(a.reshape(1, 1, 1, 1, 6), a.reshape(3, order=\"C\"))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^ wrong number of lengths
   = note: write the new shape's lengths: `a.reshape(3, 4)`

error: `reshape` takes no keyword arguments yet
  --> main.byn:12:37
   |
12 |     print(a.reshape(1, 1, 1, 1, 6), a.reshape(3, order=\"C\"))
   |                                     ^^^^^^^^^^^^^^^^^^^^^^^ `order=` is not built yet";

/// A view shares every element of its array, so it overlaps whatever the array overlaps
/// (roadmap 1.9.92): an array changed by a call cannot also be passed as its reshape or
/// transpose, or the other way round, and a loop over a view keeps the array from being
/// replaced. Each would otherwise read memory the call or the loop body has freed.
#[test]
fn views_overlap_their_array() {
    assert_eq!(check(ALIASES), ALIAS_DIAGNOSTICS);
}

/// The program of [`views_overlap_their_array`].
const ALIASES: &str = "def flat(a: InOut[Array[f64, 1]], b: Array[f64, 1]):
    a = Array([9.0])
    print(b[3])


def square(a: InOut[Array[f64, 2]], b: Array[f64, 2]):
    a = Array([[9.0]])
    print(b[1, 1])


def main():
    a = Array([1.0, 2.0, 3.0, 4.0])
    flat(a, a.reshape(4))
    m = Array([[1.0, 2.0], [3.0, 4.0]])
    square(m[:, :], m.T)
    square(m.T, m[:, :])
    square(m.reshape(2, 2), m.T)
    for x in a.reshape(4):
        a = Array([5.0])
        print(x)
";

/// What [`views_overlap_their_array`] reports.
const ALIAS_DIAGNOSTICS: &str = "error: `a` is changed by this call and also passed to it
  --> main.byn:13:13
   |
13 |     flat(a, a.reshape(4))
   |             ^^^^^^^^^^^^ `a.reshape(4)` shares its elements with `a`
  ::: main.byn:13:10
   |
13 |     flat(a, a.reshape(4))
   |          - `a` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `a.reshape(4).copy()`

error: `m[:, :]` is changed by this call and also passed to it
  --> main.byn:15:21
   |
15 |     square(m[:, :], m.T)
   |                     ^^^ `m.T` shares its elements with `m[:, :]`
  ::: main.byn:15:12
   |
15 |     square(m[:, :], m.T)
   |            ------- `m[:, :]` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `m.T.copy()`

error: `m.T` is changed by this call and also passed to it
  --> main.byn:16:17
   |
16 |     square(m.T, m[:, :])
   |                 ^^^^^^^ `m[:, :]` shares its elements with `m.T`
  ::: main.byn:16:12
   |
16 |     square(m.T, m[:, :])
   |            --- `m.T` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `m[:, :].copy()`

error: `m.reshape(2, 2)` is changed by this call and also passed to it
  --> main.byn:17:29
   |
17 |     square(m.reshape(2, 2), m.T)
   |                             ^^^ `m.T` shares its elements with `m.reshape(2, 2)`
  ::: main.byn:17:12
   |
17 |     square(m.reshape(2, 2), m.T)
   |            --------------- `m.reshape(2, 2)` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `m.T.copy()`

error: `a.reshape(4)` cannot be changed while a loop goes over it
  --> main.byn:19:9
   |
19 |         a = Array([5.0])
   |         ^ changed here
  ::: main.byn:18:14
   |
18 |     for x in a.reshape(4):
   |              ------------ the loop goes over `a.reshape(4)` here
   = note: loop over a copy instead: `for x in a.reshape(4).copy():`";

/// Only an array made in the same expression is kept in its new shape: its transpose, a second
/// reshape, and a conditional that may lend an array with a name are still views (decision 0074).
#[test]
fn only_the_reshape_of_a_new_array_is_kept() {
    let program = r"def main():
    a = Array.arange(6)
    kept = (a + 1).reshape(2, 3)
    turned = a.copy().reshape(2, 3).T
    either = (a if len(a) > 2 else a.copy()).reshape(2, 3)
    print(kept, turned, either)
";
    let expected = "error: a view of an array cannot be kept
 --> main.byn:4:14
  |
4 |     turned = a.copy().reshape(2, 3).T
  |              ^^^^^^^^^^^^^^^^^^^^^^^^ a view of the array's memory
  = note: a view can be passed to a call or assigned to, but to keep it, copy it: `a.copy().reshape(2, 3).T.copy()`

error: a view of an array cannot be kept
 --> main.byn:5:14
  |
5 |     either = (a if len(a) > 2 else a.copy()).reshape(2, 3)
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a view of the array's memory
  = note: a view can be passed to a call or assigned to, but to keep it, copy it: `(a if len(a) > 2 else a.copy()).reshape(2, 3).copy()`";
    assert_eq!(check(program), expected);
}

/// A `case` capture has a name of its own, so `reshape` of one took it for an array the function
/// owns (roadmap 1.9.1045, Neon's issue #1444): `case x:` of a borrowed `a`, or of an optional
/// parameter, reshaped a reversed view in row-major order and read past its memory. A capture
/// is now judged by what it captures: of a parameter it is not built yet, and of an array the
/// function made it is accepted.
#[test]
fn reshape_of_a_capture_is_judged_by_its_subject() {
    let program = r"def read_reshaped(a: Array[f64, 2]) -> Array[f64, 1]:
    match a:
        case x:
            return x.reshape(4).copy()


def optional(o: Array[f64, 2] | None) -> Array[f64, 1]:
    match o:
        case None:
            return Array.zeros(4)
        case x:
            return x.reshape(4).copy()


def mine() -> Array[f64, 1]:
    b = Array.zeros((2, 2))
    match b:
        case y:
            return y.reshape(4).copy()
";
    let expected = [
        "error: `reshape` of a slice, a parameter or a field is not built yet\n",
        " --> main.byn:4:20\n",
        "  |\n",
        "4 |             return x.reshape(4).copy()\n",
        "  |                    ^^^^^^^^^^^^ may not lie in memory in the new shape's order\n",
        "  = note: copy it first: `x.copy().reshape(4)`\n",
        "\n",
        "error: `reshape` of a slice, a parameter or a field is not built yet\n",
        "  --> main.byn:12:20\n",
        "   |\n",
        "12 |             return x.reshape(4).copy()\n",
        "   |                    ^^^^^^^^^^^^ may not lie in memory in the new shape's order\n",
        "   = note: copy it first: `x.copy().reshape(4)`",
    ];
    assert_eq!(check(program), expected.concat());
}

/// The diagnostics of [`unpacking_and_shapes_that_do_not_fit_are_reported`].
const UNFIT: &str = r#"error: a value of type `Array[f64, 2]` cannot be unpacked into 2 names
 --> main.byn:3:5
  |
3 |     (a, b), n = (grid.copy(), 1)
  |     ^^^^^^ does not match the value
  = note: an array unpacks into its rows on a line of its own: `first, second = grid`

error: a value of type `Array[str, 1]` cannot be unpacked into 2 names
 --> main.byn:4:5
  |
4 |     c, d = Array(["a", "b"])
  |     ^^^^ does not match the value

error: expected `i64`, found `list[i64]`
 --> main.byn:6:24
  |
6 |     print(grid.reshape(lengths))
  |                        ^^^^^^^ each length is `i64`

error: expected `i64`, found `tuple[i64, f64]`
 --> main.byn:8:24
  |
8 |     print(grid.reshape(mixed))
  |                        ^^^^^ each length is `i64`"#;

/// What [`an_order_of_axes_that_does_not_fit_is_reported`] reports.
const ORDERS: &str = "error: `transpose` names every axis of `Array[f64, 3]`, which has 3 axes, but 2 are given
 --> main.byn:4:11
  |
4 |     print(c.transpose(1, 0))
  |           ^^^^^^^^^^^^^^^^^ an axis is missing
  = note: write all the axes in their new order, or none to turn them all round

error: axis 1 is named twice
 --> main.byn:5:29
  |
5 |     print(c.transpose(0, 1, 1))
  |                             ^ named before
  = note: `transpose` names each axis once, in the new order

error: axis 3 is out of range for `Array[f64, 3]`, which has 3 axes
 --> main.byn:6:30
  |
6 |     print(c.transpose((0, 1, 3)))
  |                              ^ no such axis
  = note: an array of rank 3 has axes 0 to 2, or -3 to -1 counted from the last

error: `n` is not a constant
 --> main.byn:7:23
  |
7 |     print(c.transpose(n, 1, 0))
  |                       ^ used in a constant expression

error: `transpose` takes no keyword arguments
 --> main.byn:8:11
  |
8 |     print(c.transpose(axes=(1, 2, 0)))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^ a keyword argument given
  = note: write the axes in order: `c.transpose(1, 2, 0)`

error: a view of an array cannot be kept
 --> main.byn:9:9
  |
9 |     d = c.transpose(1, 2, 0)
  |         ^^^^^^^^^^^^^^^^^^^^ a view of the array's memory
  = note: a view can be passed to a call or assigned to, but to keep it, copy it: `c.transpose(1, 2, 0).copy()`";
