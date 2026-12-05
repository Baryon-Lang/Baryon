//! `a.clip(lo, hi)`, `a.round(decimals)` and `a.nonzero()` (roadmap 1.14.12), built and run:
//! each program prints what the same lines print in `NumPy` 2.5.3, and the rounded floats have
//! `NumPy`'s bits.

use super::{baryon_build, package};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name` and runs it, giving its exit status, what it printed
/// and what it wrote to standard error.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{output:?}");
    let ran = Command::new(&executable).output()?;
    Ok((
        ran.status.code(),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    ))
}

/// `clip` of floats with a NaN element and a NaN bound, of whole numbers with whole and float
/// bounds, and with the bounds crossed; `round` to places, to tens and hundreds, of whole
/// numbers, of `f32` and of a matrix; `nonzero` with `-0.0` and NaN, and of `bool`s. Every
/// line is `NumPy`'s, with each rounded float written to 17 digits to compare its bits.
#[test]
fn clip_round_and_nonzero_are_numpys() {
    let program = "\
import math


def main() -> None:
    a = Array([[1.0, math.nan], [5.0, -3.0]])
    print(a.clip(0.0, 2.0))
    print(Array([1, 5, 9]).clip(2.5, 7), Array([1, 5, 9]).clip(2, 7))
    print(Array([1, 5, 9]).clip(7, 2), Array([1.0, 5.0]).clip(math.nan, 2.0))
    r = Array([0.125, 2.675, 1.005, -2.5, 1234.5678, 1e300, 5e-324]).round(2)
    for i in range(len(r)):
        print(f\"{r[i]:.17g}\")
    print(Array([1234.5678, 1250.0, 1350.0]).round(decimals=-2))
    print(Array([15, 25, -15, -25, 14]).round(-1), Array([15, 25]).round(3))
    print(Array([1.25, 2.35]).astype(f32).round(1), Array([[1.25, 2.35], [-0.5, 7.0]]).round(1))
    print(Array([0.0, -0.0, 3.0, math.nan, 0.5]).nonzero()[0])
    (positions,) = Array([True, False, True]).nonzero()
    print(positions, len(Array([0, 0]).nonzero()[0]))
";
    let (status, printed, errors) = run("numpy-methods", program).unwrap();
    assert_eq!(errors, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
[[ 1. nan]
 [ 2.  0.]]
[2.5 5.  7. ] [2 5 7]
[2 2 2] [nan nan]
0.12
2.6800000000000002
1
-2.5
1234.5699999999999
1.0000000000000001e+300
0
[1200. 1200. 1400.]
[ 20  20 -20 -20  10] [15 25]
[1.2 2.4] [[ 1.2  2.4]
 [-0.5  7. ]]
[2 3 4]
[0 2] 0
"
    );
}
