//! End-to-end build and execution tests for `interp1d` (roadmap 3.21.6):
//! verifies all six `__init__` overloads (decision 0086), copy isolation, `SciPy` 1.18.1 exact
//! values across kinds and fill modes, panic messages on invalid inputs, and the worked example
//! documented in `docs/reference/interpolation.md`.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// Baryon program exercising all six `interp1d.__init__` overloads, literal promotion
/// (`fill_value=0`), keyword/positional forms, `axis`/`copy`/`assume_sorted`, and copy isolation.
const OVERLOADS_PROGRAM: &str = r#"from interpolate import interp1d


def main():
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    y = Array([0.0, 1.0, 4.0, 9.0, 16.0])

    f_default = interp1d(x, y)
    f_cubic = interp1d(x, y, "cubic")
    f_quad_int = interp1d(x, y, 2)
    f_fill_f64 = interp1d(x, y, bounds_error=False, fill_value=-1.0)
    f_fill_int = interp1d(x, y, bounds_error=False, fill_value=0)
    f_fill_tuple = interp1d(x, y, bounds_error=False, fill_value=(-1.0, 2.0))
    f_extrap = interp1d(x, y, fill_value="extrapolate")
    f_k3_extrap = interp1d(x, y, kind=3, fill_value="extrapolate")
    f_k2_tuple = interp1d(x, y, 2, -1, True, False, fill_value=(-3.0, 7.0), assume_sorted=True)
    f_prev_extrap = interp1d(x, y, "previous", fill_value="extrapolate")
    f_next_extrap = interp1d(x, y, "next", fill_value="extrapolate")
    f_near = interp1d(x, y, "nearest")
    f_near_up = interp1d(x, y, "nearest-up")
    f_zero = interp1d(x, y, "zero")
    f_slinear = interp1d(x, y, "slinear")
    f_axis_copy = interp1d(
        x, y, "linear", axis=0, copy=False, bounds_error=False, fill_value=9.0, assume_sorted=True
    )

    # Mutate caller arrays after construction to verify `interp1d` owns copies.
    x[0] = 99.0
    y[1] = -99.0

    print(f_default(1.5), f_cubic(1.5), f_quad_int(1.5))
    print(f_fill_f64(-0.5), f_fill_f64(4.5))
    print(f_fill_int(-0.5), f_fill_int(4.5))
    print(f_fill_tuple(-0.5), f_fill_tuple(4.5))
    print(f_extrap(-1.0), f_extrap(5.0))
    print(f_k3_extrap(-1.0), f_k3_extrap(5.0))
    print(f_k2_tuple(-0.5), f_k2_tuple(2.5), f_k2_tuple(4.5))
    print(f_prev_extrap(-0.5), f_prev_extrap(4.5))
    print(f_next_extrap(-0.5), f_next_extrap(4.5))
    print(f_near(1.5), f_near_up(1.5), f_zero(1.5), f_slinear(1.5))
    print(f_axis_copy(1.5), f_axis_copy(5.0))
    print(f_default(0.0), f_default(1.0))
"#;

/// Expected output matching `SciPy` 1.18.1 for [`OVERLOADS_PROGRAM`].
const OVERLOADS_EXPECTED: &str = "\
2.5 2.2499999999999996 2.25
-1.0 -1.0
0.0 0.0
-1.0 2.0
-1.0 23.0
0.9999999999999973 24.99999999999999
-3.0 6.25 7.0
nan 16.0
0.0 nan
1.0 4.0 1.0 2.5
2.5 9.0
0.0 1.0
";

/// All six `interp1d.__init__` overloads compile unambiguously, copy their inputs, and print
/// `SciPy` 1.18.1's exact outputs.
#[test]
fn interp1d_overloads_and_copy_isolation() {
    prints("interp1d-overloads", OVERLOADS_PROGRAM, OVERLOADS_EXPECTED).unwrap();
}

/// Single program dispatching invalid-input panic checks by `argv[1]`.
const PANICS_PROGRAM: &str = r#"from math import nan
from sys import argv
from interpolate import interp1d


def main():
    case = argv[1].copy()
    x = Array([0.0, 1.0, 2.0, 3.0])
    y = Array([1.0, 2.0, 0.0, 3.0])
    f = interp1d(x, y)
    empty: Array[f64, 1] = Array.zeros(0)

    if case == "len_mismatch":
        print(interp1d(Array([0.0, 1.0]), Array([1.0, 2.0, 3.0]))(0.5))
    elif case == "empty":
        print(interp1d(empty, empty)(0.5))
    elif case == "bad_kind":
        print(interp1d(x, y, kind="bogus")(0.5))
    elif case == "neg_k":
        print(interp1d(x, y, kind=-1)(0.5))
    elif case == "extrap_and_raise":
        print(interp1d(x, y, bounds_error=True, fill_value="extrapolate")(0.5))
    elif case == "bad_fill_str":
        print(interp1d(x, y, bounds_error=False, fill_value="nope")(0.5))
    elif case == "below":
        print(f(-0.5))
    elif case == "above":
        print(f(3.5))
    elif case == "n1_slinear":
        print(interp1d(Array([1.0]), Array([5.0]), kind="slinear")(1.0))
    elif case == "n3_cubic":
        print(interp1d(Array([0.0, 1.0, 2.0]), Array([1.0, 2.0, 3.0]), kind="cubic")(1.0))
    elif case == "all_nan_cubic":
        print(interp1d(Array([nan, nan, nan, nan]), y, kind="cubic")(1.0))
    elif case == "dup_cubic":
        print(interp1d(Array([0.0, 1.0, 1.0, 2.0]), y, kind="cubic")(1.0))
    else:
        assert False, f"unknown case {case}"
"#;

/// Invalid constructor arguments and out-of-bounds queries panic with status 101 and `SciPy`'s
/// diagnostic messages.
#[test]
fn invalid_inputs_panic_with_expected_messages() {
    let cases = [
        (
            "len_mismatch",
            "x and y arrays must be equal in length along interpolation axis.",
        ),
        (
            "empty",
            "cannot reshape array of size 0 into shape (0,newaxis)",
        ),
        (
            "bad_kind",
            "bogus is unsupported: Use fitpack routines for other types.",
        ),
        ("neg_k", "Expect non-negative k."),
        (
            "extrap_and_raise",
            "Cannot extrapolate and raise at the same time.",
        ),
        ("bad_fill_str", "could not convert string to float: 'nope'"),
        (
            "below",
            "A value (-0.5) in x_new is below the interpolation range's minimum value (0.0).",
        ),
        (
            "above",
            "A value (3.5) in x_new is above the interpolation range's maximum value (3.0).",
        ),
        ("n1_slinear", "x and y arrays must have at least 2 entries"),
        (
            "n3_cubic",
            "The number of derivatives at boundaries does not match: expected 1, got 0+0",
        ),
        ("all_nan_cubic", "`x` array is all-nan"),
        ("dup_cubic", "Expect x to not have duplicates"),
    ];

    let dir = package("interp1d-panics", &[("main.byn", PANICS_PROGRAM)]).unwrap();
    let (built, executable) = baryon_build(&dir).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    for &(case, needle) in &cases {
        let run = Command::new(&executable).arg(case).output().unwrap();
        let report = panic_report(&run);
        assert_eq!(run.status.code(), Some(101), "{case}: {report}");
        assert!(
            report.contains(needle),
            "{case}: expected `{needle}` in `{report}`"
        );
    }
}

/// The worked example in `docs/reference/interpolation.md` compiles, runs, and prints `SciPy`'s
/// exact output.
#[test]
fn doc_worked_example_matches_scipy() {
    let example = r#"from interpolate import interp1d


def main():
    x = Array([2.0, 0.0, 3.0, 1.0, 4.0])
    y = Array([4.0, 0.0, 9.0, 1.0, 16.0])
    linear = interp1d(x, y, bounds_error=False, fill_value=(-1.0, 20.0))
    cubic = interp1d(x, y, kind="cubic", fill_value="extrapolate")
    print(f"linear: {linear(-0.5):.2f} {linear(1.5):.2f} {linear(5.0):.2f}")
    print(f"cubic: {cubic(-1.0):.2f} {cubic(1.5):.2f} {cubic(5.0):.2f}")
"#;
    let expected = "\
linear: -1.00 2.50 20.00
cubic: 1.00 2.25 25.00
";
    prints("interp1d-doc-example", example, expected).unwrap();
}
