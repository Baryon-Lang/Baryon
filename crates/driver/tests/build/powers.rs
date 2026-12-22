//! Powers of floats give the same bits in a debug and a release build (decision 0048, roadmap
//! 1.9.2045, issue #1946): both compute `**` with an exponent written as 2, 0.5 or -1 as `x * x`,
//! a square root or `1 / x`, and any other `**`, and every `math.pow`, with the C library's `pow`.

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Counts, over 20,000 numbers, the powers that are not what both builds must compute: the three
/// short ones on an `f64`, an `f32`, a type parameter, an array and in place, and `math.pow` and a
/// variable exponent, which must agree with each other. Before the fix a debug build counted some
/// of the first three and a release build some of the last. Then it prints powers no equation
/// gives, which only the comparison of the two builds' output checks: those of 8 and 0.25
/// differed in every second line.
const PROGRAM: &str = "\
import math


def raised(x: f64, n: f64) -> f64:
    return x ** n


def generic[T: Float](x: T) -> T:
    return x ** 2 + x ** 0.5 + x ** -1


def main():
    z = 147.94389253408883
    print(147.94389253408883 ** 2, math.pow(z, 2.0), raised(z, 2.0))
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
    exponents = [2.0, 0.5, -1.0]
    for i in range(n):
        v = x[i]
        w = f32(v)
        u = v
        u **= 2
        different[0] += int(v ** 2 != v * v) + int(squares[i] != v * v) + int(u != v * v)
        different[1] += int(v ** 0.5 != math.sqrt(v)) + int(roots[i] != math.sqrt(v))
        different[2] += int(v ** -1 != 1.0 / v) + int(inverses[i] != 1.0 / v)
        different[3] += int(w ** 2 != w * w) + int(w ** 0.5 != math.sqrt(w))
        different[3] += int(generic(v) != v * v + math.sqrt(v) + 1.0 / v)
        different[4] += int(math.pow(v, 2.0) != raised(v, exponents[0]))
        different[4] += int(math.pow(v, 0.5) != raised(v, exponents[1]))
        different[4] += int(math.pow(v, -1.0) != raised(v, exponents[2]))
        different[4] += int(math.pow(2.0, v) != 2.0 ** v)
    print(different)
    for z in [-0.0, -math.inf, math.inf, math.nan, -4.0]:
        print(z ** 0.5, z ** 2, z ** -1, raised(z, 0.5), raised(z, -1.0), math.pow(z, 0.5))
    print(2.0 ** -1074, 2.0 ** 1023, 2.0 ** 1024, 10.0 ** 3)
    for i in range(20):
        v = x[i]
        print(8.0 ** (v / 10.0), 0.25 ** v, v ** 3, v ** -0.5, 10.0 ** (v / 7.0))
    edges = Array([-0.0, -math.inf, math.nan, 4.0])
    print(edges ** 0.5, edges ** -1)
    print(2.0 ** 0.3, math.exp2(0.7), 8.0 ** 0.37, 3.0 ** 0.37)
";

/// Both builds print the same, and the values the reference states.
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
21887.395338138023 21887.395338138027 21887.395338138027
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
