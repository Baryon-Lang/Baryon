//! Powers of floats, and `math` functions of `f32` constants, give the same bits in a debug and a
//! release build (decision 0048, roadmap 1.9.2045 and 1.9.2048, issues #1946 and #1957). Both
//! builds compute `**` with an exponent written as 2, 0.5 or -1 as `x * x`, a square root or
//! `1 / x`, and any other `**`, and every `math` function, with the C library.

use super::{BARYON, build_runtime, package, stderr};
use std::fmt::Write as _;
use std::io;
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

/// Builds `program` as the package `name` without and with `--release`; what each prints.
fn both_builds(name: &str, program: &str) -> io::Result<[String; 2]> {
    build_runtime();
    let directory = package(name, &[("main.byn", program)])?;
    let printed = |mode: &[&str], build: &str| -> io::Result<String> {
        let executable = directory.join(build);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert_eq!(stderr(&ran), "");
        Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
    };
    Ok([printed(&[], "debug")?, printed(&["--release"], "release")?])
}

/// Both builds print the same, and the values the reference states.
#[test]
fn powers_are_the_same_in_both_builds() {
    let [debug, release] = both_builds("powers", PROGRAM).unwrap();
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
    assert!(debug.starts_with(expected), "{debug}");
    assert_eq!(debug, release);
}

/// `math` functions of an `f32` constant, which a release build once worked out in `f64`
/// (roadmap 1.9.2048, issue #1957), each beside the same function of a list's element, which no
/// build can work out early. Every line holds one number twice, and the two builds print the same.
const NARROW: &str = "\
import math


def main():
    held: list[f32] = [1.2621893882751465, 0.3300131559371948]
    print(math.sinh(f32(1.2621893882751465)), math.sinh(held[0]))
    print(math.cosh(f32(1.2621893882751465)), math.cosh(held[0]))
    different = 0
CHECKS    print(different)
    held[0] = 1.2621893882751465
    print(f32(1.2621893882751465) ** f32(0.3300131559371948), held[0] ** held[1])
";

/// The functions of one `f32` that `NARROW` compares, at twenty constants each.
const FUNCTIONS: [&str; 15] = [
    "sinh", "cosh", "tanh", "sin", "cos", "tan", "asin", "acos", "atan", "exp", "exp2", "log",
    "log2", "log10", "cbrt",
];

/// A constant argument gives what the same number gives when the program computes it.
#[test]
fn f32_functions_of_constants_are_the_same_in_both_builds() {
    let mut checks = String::new();
    for step in 1..=20_u8 {
        let value = f32::from(step) * 0.047_19;
        for function in FUNCTIONS {
            let _ = writeln!(checks, "    held[0] = {value}");
            let _ = writeln!(
                checks,
                "    different += int(math.{function}(f32({value})) != math.{function}(held[0]))"
            );
        }
    }
    let [debug, release] =
        both_builds("narrow-functions", &NARROW.replace("CHECKS", &checks)).unwrap();
    assert_eq!(debug, release);
    for line in debug.lines().filter(|line| *line != "0") {
        let (constant, computed) = line.split_once(' ').unwrap();
        assert_eq!(constant, computed);
    }
    assert!(debug.contains("\n0\n"), "{debug}");
}
