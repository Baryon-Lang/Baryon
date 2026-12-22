//! Powers of floats give the same bits in a debug and a release build (decision 0048, roadmap
//! 1.9.2045, issue #1946): both compute `x ** 2` as `x * x`, `x ** 0.5` as a square root,
//! `x ** -1` as `1 / x` and `2 ** y` as `exp2(y)`, however the exponent is written, and any other
//! power with the C library's `pow`.

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Counts the powers that are not the value both builds must compute, over 20,000 numbers, each
/// kind written with a constant exponent, a variable one, on an `f32`, on an array and in place.
/// Before the fix a debug build counted some of every kind. Then it prints powers no equation
/// gives, which only the comparison of the two builds' output checks: those of 8 and 0.25
/// differed in every second line.
const PROGRAM: &str = "\
import math


def raised(x: f64, n: f64) -> f64:
    return x ** n


def main():
    print(147.94389253408883 ** 2, 133.07189760354348 ** 2)
    n = 20000
    x: Array[f64, 1] = Array.zeros(n)
    state = 1
    for i in range(n):
        state = state * 48271 % 2147483647
        x[i] = float(state) / 2147483647.0 * 200.0
    squares = x ** 2
    roots = x ** 0.5
    inverses = x.copy()
    inverses **= -1.0
    different = [0, 0, 0, 0, 0]
    for i in range(n):
        v = x[i]
        w = f32(v)
        different[0] += int(v ** 2 != v * v) + int(raised(v, 2.0) != v * v) + int(squares[i] != v * v)
        different[1] += int(v ** 0.5 != math.sqrt(v)) + int(raised(v, 0.5) != math.sqrt(v))
        different[1] += int(roots[i] != math.sqrt(v))
        different[2] += int(v ** -1 != 1.0 / v) + int(raised(v, -1.0) != 1.0 / v)
        different[2] += int(inverses[i] != 1.0 / v)
        different[3] += int(2.0 ** v != math.exp2(v)) + int(raised(2.0, v) != math.exp2(v))
        different[4] += int(w ** f32(2.0) != w * w) + int(w ** f32(0.5) != math.sqrt(w))
    print(different)
    for z in [-0.0, -math.inf, math.inf, math.nan, -4.0]:
        print(z ** 0.5, z ** 2, z ** -1, raised(z, 0.5), raised(z, -1.0), math.pow(z, 0.5))
    print(2.0 ** -1074, 2.0 ** 1023, 2.0 ** 1024, 10.0 ** 3)
    for i in range(20):
        v = x[i]
        print(8.0 ** (v / 10.0), 0.25 ** v, v ** 3, v ** -0.5, 10.0 ** (v / 7.0))
    print(2.0 ** 0.3, math.exp2(0.7), 8.0 ** 0.37, 3.0 ** 0.37)
";

/// Both builds print the same, and the values are those the reference states.
#[test]
fn powers_are_the_same_in_both_builds() {
    build_runtime();
    let directory = package("powers", &[("main.byn", PROGRAM)]).unwrap();
    let mut outputs = Vec::new();
    for (mode, name) in [(&[][..], "debug"), (&["--release"][..], "release")] {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output().unwrap();
        assert_eq!(stderr(&ran), "");
        outputs.push(String::from_utf8_lossy(&ran.stdout).into_owned());
    }
    let expected = "\
21887.395338138023 17708.12993180796
[0, 0, 0, 0, 0]
0.0 0.0 -inf 0.0 -inf 0.0
inf inf -0.0 inf -0.0 inf
inf inf 0.0 inf 0.0 inf
nan nan nan nan nan nan
nan 16.0 -0.25 nan -0.25 nan
5e-324 8.98846567431158e+307 inf 1000.0
";
    assert!(outputs[0].starts_with(expected), "{}", outputs[0]);
    assert_eq!(outputs[0], outputs[1]);
}
