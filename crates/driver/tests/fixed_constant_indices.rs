//! A constant index into a `Fixed` array past its dimension's length is a check error (roadmap
//! 1.9.878, Neon's issue #1331). Before, the checker counted only the indices and lowering left
//! out the bounds check for any constant index into a `Fixed` array, so `v[5] = 999.0` on a
//! `Fixed[f64, (3,)]` overwrote the stack's return address, `a[1][5]` wrote past a heap array of
//! `Fixed` elements, `v[-4]` read uninitialised stack, and `a[1][-10] += 1.0` under
//! `prange(accumulate=a)` crashed.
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

/// Neon's four programs, in one: a write past a heap array's `Fixed` element, a write past a
/// local `Fixed`, a negative read before one, and a write past one in a `prange` that
/// accumulates. Each is one error at the index.
#[test]
fn constant_indices_past_a_fixed_array_are_errors() {
    let program = r"
Vec3 = Fixed[f64, (3,)]


def peek(v: Vec3) -> f64:
    return v[-4]


def main():
    a: Array[Vec3, 1] = Array.zeros(2, dtype=Vec3)
    a[1][5] = 999.0
    v = Vec3.zeros()
    v[5] = 999.0
    for i in prange(4, accumulate=a):
        a[1][-10] += 1.0
    print(peek(v), a[0][0])
";
    assert_eq!(
        check_one(program),
        "\
error: index -4 is out of range for dimension 0 of length 3
 --> main.byn:5:14
  |
5 |     return v[-4]
  |              ^^ an index from -3 to 2 fits

error: index 5 is out of range for dimension 0 of length 3
  --> main.byn:10:10
   |
10 |     a[1][5] = 999.0
   |          ^ an index from -3 to 2 fits

error: index 5 is out of range for dimension 0 of length 3
  --> main.byn:12:7
   |
12 |     v[5] = 999.0
   |       ^ an index from -3 to 2 fits

error: index -10 is out of range for dimension 0 of length 3
  --> main.byn:14:14
   |
14 |         a[1][-10] += 1.0
   |              ^^^ an index from -3 to 2 fits"
    );
}

/// Each dimension is held to its own length, a `Final` constant counts as a constant, and a
/// dimension of length zero takes no index at all.
#[test]
fn each_dimension_and_constant_is_checked() {
    let program = r"
M = Fixed[f64, (2, 3)]
Empty = Fixed[f64, (0,)]
K: Final = 3


def main():
    m = M.zeros()
    print(m[0, K], m[2, 0])
    z = Empty.zeros()
    print(z[0])
";
    assert_eq!(
        check_one(program),
        "\
error: index 3 is out of range for dimension 1 of length 3
 --> main.byn:8:16
  |
8 |     print(m[0, K], m[2, 0])
  |                ^ an index from -3 to 2 fits

error: index 2 is out of range for dimension 0 of length 2
 --> main.byn:8:22
  |
8 |     print(m[0, K], m[2, 0])
  |                      ^ an index from -2 to 1 fits

error: index 0 is out of range for dimension 0 of length 0
  --> main.byn:10:13
   |
10 |     print(z[0])
   |             ^ this dimension holds no elements"
    );
}

/// Every index from `-length` to `length - 1` in each dimension is clean, as are a slice and
/// an index known only when the program runs, which keeps its bounds check.
#[test]
fn indices_in_range_check_clean() {
    let program = r"
M = Fixed[f64, (2, 3)]


def main():
    m = M.zeros()
    m[1, -3] = 1.5
    m[-1, 2] = 2.5
    i = 7
    print(m[1, 0], m[1, -1], m[-2, 0], m[0, 0:2], m[0, i])
";
    assert_eq!(check_one(program), "");
}

/// `MIN % -1` is 0, as in Python and in the built program, so a constant index written with it
/// is checked like any other (roadmap 1.9.1189, Neon's issue #1639). As an overflow it left the
/// index unchecked, and `v.unchecked[...]` read before the array.
#[test]
fn the_remainder_of_the_smallest_integer_by_minus_one_is_checked() {
    let program = r"Vec3 = Fixed[f64, (3,)]


def main():
    v = Vec3(10.0, 20.0, 30.0)
    with unsafe:
        print(v.unchecked[((-9223372036854775808) % -1) - 4])
";
    assert_eq!(
        check_one(program),
        "\
error: index -4 is out of range for dimension 0 of length 3
 --> main.byn:7:27
  |
7 |         print(v.unchecked[((-9223372036854775808) % -1) - 4])
  |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ an index from -3 to 2 fits"
    );
}
