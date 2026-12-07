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

/// Keeping a view, `reshape` of a parameter or a slice, a length of `-1`, `.T` of a rank-1
/// array, five lengths and `order=` are each reported where they are written; `reshape` of a
/// new array, `a[0:1, :].copy()`, is accepted.
#[test]
fn misuses_of_views_are_reported() {
    assert_eq!(check(PROGRAM), DIAGNOSTICS);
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
    d = a.reshape(-1)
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
  = note: a view can be passed to a call or assigned to, but to keep it, copy it: `a.reshape(3, 2).copy()`

error: a length of `-1` in `reshape` is not built yet
 --> main.byn:9:19
  |
9 |     d = a.reshape(-1)
  |                   ^^ worked out from the others in NumPy
  = note: write the length out: `a.size // n`

error: `.T` takes an array of rank 2, found `Array[f64, 1]`
  --> main.byn:11:11
   |
11 |     print(v.T, a[0:1, :].reshape(3), a[0:1, :].copy().reshape(3))
   |           ^^^ not rank 2
   = note: a rank-1 array is its own transpose; higher ranks are not built yet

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
