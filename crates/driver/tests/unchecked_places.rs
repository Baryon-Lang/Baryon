//! `a.unchecked[i]` is the element `a[i]` to every check of places (roadmap 1.9.143, Neon's
//! 1.9.975, issues #801 and #811): exclusivity, moves and the parallel-loop rule. Before, the
//! attribute counted as a field, so `f(v[0], v.unchecked[0])` passed one element as `InOut`
//! and read-only at once and release builds miscompiled it, and on a list, where `.unchecked`
//! does not exist, an element moved out unchecked and was freed twice.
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
