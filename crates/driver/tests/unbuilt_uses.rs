//! Uses of a value that no later stage builds, or that Python refuses too, through every stage up
//! to the type checker (issue #2582): the check passed them, and the build then stopped with
//! "the compiler cannot handle ... yet".
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// One use on each line of `main` that has a mistake.
const USES: &str = r#"from astrobaryon import units as u


class Plain(Struct):
    n: int

    def __del__(self: InOut[Self]):
        print("gone")


def double(x: int) -> int:
    return 2 * x


def main():
    a = {"x": [1]}
    b = {"y": [2]}
    print(a | b)
    p: Plain | None = Plain(1)
    q: Plain | None = None
    print(p == q, p is None, p == None)
    words = Array(["a", "b"])
    print((1, words.copy()) == (1, words))
    print(len(double), len(2.0 * u.m), len(Array([1.0]) * u.m))
    print(sum(Array([1.0 + 2.0j]), 1j))
    v = Fixed([1.0, 2.0])
    held = {"k": Plain(1)}
    held.update({"m": Plain(2)})
"#;

/// What the check says of [`USES`].
const EXPECTED: &str = r#"error: `|` of two dicts would copy values that own memory
  --> main.byn:18:11
   |
18 |     print(a | b)
   |           ^^^^^ not copied unasked
   = note: copy one and add the other to it: `both = a.copy()`, then `both.update(b)`

error: `==` cannot compare `Plain` values
  --> main.byn:21:12
   |
21 |     print(p == q, p is None, p == None)
   |            ^^^^^ no `__eq__` that fits
   = note: `Plain` needs `def __eq__(self, other: Plain) -> bool`, which says when two are equal

error: `==` cannot compare `Array[str, 1]` values
  --> main.byn:23:28
   |
23 |     print((1, words.copy()) == (1, words))
   |                            ^^^^^^^^^^^^^^ not built yet
   = note: values of this type are not compared yet; loop over them and compare the values you need

error: a value of type `Callable[[i64], i64]` has no length
  --> main.byn:24:15
   |
24 |     print(len(double), len(2.0 * u.m), len(Array([1.0]) * u.m))
   |               ^^^^^^ not a sequence
   = note: `len` takes a `str`, a `list`, a `dict`, an array or a frame

error: a value of type `Quantity[f64, m]` has no length
  --> main.byn:24:28
   |
24 |     print(len(double), len(2.0 * u.m), len(Array([1.0]) * u.m))
   |                            ^^^^^^^^^ not a sequence
   = note: `len` takes a `str`, a `list`, a `dict`, an array or a frame

error: `sum` of these complex numbers is not built yet
  --> main.byn:25:15
   |
25 |     print(sum(Array([1.0 + 2.0j]), 1j))
   |               ^^^^^^^^^^^^^^^^^^^ complex numbers
   = note: add the start to the sum of the array: `start + z.sum()`

error: `Fixed(...)` has no element type and shape
  --> main.byn:26:9
   |
26 |     v = Fixed([1.0, 2.0])
   |         ^^^^^^^^^^^^^^^^^ which `Fixed`?
   = note: name the type and give it the numbers: `Vec3 = Fixed[f64, (3,)]`, then `Vec3(1.0, 2.0, 3.0)`

error: `dict[str, Plain]` has no copy
  --> main.byn:28:17
   |
28 |     held.update({"m": Plain(2)})
   |                 ^^^^^^^^^^^^^^^ copied here
   = note: `Plain` has a `__del__`, which would run once for each copy; give `Plain` a method `def copy(self) -> Plain` that says what a copy is"#;

/// Each is an error of the check, which says what to write; the comparison with `None` and the
/// length of an array with a unit on the same lines are right.
#[test]
fn uses_that_do_not_build_are_check_errors() {
    assert_eq!(check_one(USES), EXPECTED);
}
