//! `a.unchecked[i]` is the element `a[i]` to every check of places (roadmap 1.9.143, Neon's
//! 1.9.975, issues #801 and #811): exclusivity, moves and the parallel-loop rule. Before, the
//! attribute counted as a field, so `f(v[0], v.unchecked[0])` passed one element as `InOut`
//! and read-only at once and release builds miscompiled it, and on a list, where `.unchecked`
//! does not exist, an element moved out unchecked and was freed twice. Outside `with unsafe:`,
//! `.unchecked` is an error (roadmap 1.9.1002, Neon's issue #1372).
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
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

/// An element passed `InOut` and read unchecked in one call, `.unchecked` on a list, and an
/// unchecked write in a parallel loop next to a read of another element: each is the error
/// the checked form gets, or a plain one for the list (roadmap 1.9.144).
#[test]
fn an_unchecked_element_is_the_element() {
    let program = r#"
Big = Fixed[f64, (8,)]


def keep_apart(x: InOut[Big], y: Big) -> f64:
    x[0] = 99.0
    return y[0]


def eats(s: Owned[str]) -> i64:
    return len(s)


def main():
    v = Array.zeros(2, dtype=Big)
    xs = ["a", "b"]
    a = Array.zeros(8)
    with unsafe:
        print(keep_apart(v[0], v.unchecked[0]))
        print(eats(xs.unchecked[0]))
    for i in prange(8):
        with unsafe:
            a.unchecked[i] = a[7 - i] + 1.0
"#;
    assert_eq!(check_one(program), EXPECTED);
}

/// What [`an_unchecked_element_is_the_element`] reports.
const EXPECTED: &str = "\
error: `v[0]` is changed by this call and also passed to it
  --> main.byn:18:32
   |
18 |         print(keep_apart(v[0], v.unchecked[0]))
   |                                ^^^^^^^^^^^^^^ `v.unchecked[0]` may be the same as `v[0]`: indices are not compared
  ::: main.byn:18:26
   |
18 |         print(keep_apart(v[0], v.unchecked[0]))
   |                          ---- `v[0]` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; read it into a variable first: `value = v.unchecked[0]`

error: `list[str]` has no attribute `unchecked`
  --> main.byn:19:20
   |
19 |         print(eats(xs.unchecked[0]))
   |                    ^^^^^^^^^^^^ not an array
   = note: `.unchecked` reads an element of an `Array` or a `Fixed` with no bounds check; index anything else as usual, `xs[i]`

error: an iteration of this parallel loop may read an element of `a` that another iteration writes
  --> main.byn:22:30
   |
22 |             a.unchecked[i] = a[7 - i] + 1.0
   |                              ^^^^^^^^ indexed by `7 - i`, not by the loop variable `i`
  ::: main.byn:20:14
   |
20 |     for i in prange(8):
   |              --------- iterations run in parallel
   = note: an array the loop writes may be read only at the loop variable's index; read a copy made before the loop instead";

/// Unchecked reads and writes of distinct places of an array and of a `Fixed` element, and
/// `InOut` of one element next to an unchecked read of another variable, check clean.
#[test]
fn unchecked_reads_and_writes_check_clean() {
    let program = r"
Big = Fixed[f64, (2,)]


def bump(x: InOut[Big], by: f64):
    x[0] += by


def main():
    a = Array([1.0, 2.0, 3.0])
    v = Array.zeros(2, dtype=Big)
    with unsafe:
        z = a.unchecked[1]
        a.unchecked[0] = a.unchecked[2]
        v.unchecked[0][1] = 5.0
        bump(v.unchecked[1], a.unchecked[0])
    print(z, a, v[0][1])
";
    assert_eq!(check_one(program), "");
}

/// `.unchecked` outside `with unsafe:` is an error (roadmap 1.9.1002, Neon's issue #1372): the
/// checker never tracked the block, so safe code skipped bounds checks and wrote past the end.
#[test]
fn unchecked_access_needs_an_unsafe_block() {
    let program = r"def main():
    a = Array.zeros(2)
    a.unchecked[10] = 42.0
    print(a.unchecked[10])
    with unsafe:
        a.unchecked[1] = 1.0
";
    assert_eq!(
        check_one(program),
        "\
error: `unchecked` skips the bounds check, so it needs `with unsafe:`
 --> main.byn:3:5
  |
3 |     a.unchecked[10] = 42.0
  |     ^^^^^^^^^^^ outside `with unsafe:`
  = note: put the access inside `with unsafe:`, or index the array itself: `a[i]`

error: `unchecked` skips the bounds check, so it needs `with unsafe:`
 --> main.byn:4:11
  |
4 |     print(a.unchecked[10])
  |           ^^^^^^^^^^^ outside `with unsafe:`
  = note: put the access inside `with unsafe:`, or index the array itself: `a[i]`"
    );
}

/// On a quantity, `q.unchecked[i]` and `q.value[i]` are the element `q[i]` too (roadmap
/// 1.9.1106, Neon's issue #1524): both counted as fields, so a call given `q.unchecked[0]` as
/// `InOut` and `q[0]` got two `noalias` pointers to one element and release builds
/// miscompiled it.
#[test]
fn an_unchecked_or_value_element_of_a_quantity_is_the_element() {
    let program = r"
from astrobaryon import units as u


def alias(a: InOut[f64], b: Quantity[Array[f64, 1], u.m]) -> f64:
    a = 20.0
    return b[0].value


def main():
    q = Array([1.0, 2.0]) * u.m
    with unsafe:
        print(alias(q.unchecked[0], q))
    print(alias(q.value[0], q))
";
    assert_eq!(
        check_one(program),
        "error: `q.unchecked[0]` is changed by this call and also passed to it
  --> main.byn:12:37
   |
12 |         print(alias(q.unchecked[0], q))
   |                                     ^ `q` contains `q.unchecked[0]`
  ::: main.byn:12:21
   |
12 |         print(alias(q.unchecked[0], q))
   |                     -------------- `q.unchecked[0]` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a \
copy: `q.copy()`

error: `q.value[0]` is changed by this call and also passed to it
  --> main.byn:13:29
   |
13 |     print(alias(q.value[0], q))
   |                             ^ `q` contains `q.value[0]`
  ::: main.byn:13:17
   |
13 |     print(alias(q.value[0], q))
   |                 ---------- `q.value[0]` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a \
copy: `q.copy()`

error: `q.value` is a copy, so a change to it would be lost
  --> main.byn:13:17
   |
13 |     print(alias(q.value[0], q))
   |                 ^^^^^^^^^^ a new value on every read
   = note: change `q` itself, with a value that has a unit, as in `q[0] = 9.0 * u.m`, or name the \
copy first, `value = q.value`"
    );
}
