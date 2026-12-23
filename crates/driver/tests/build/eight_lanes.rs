//! Loops of `math.exp`, `math.sin`, `math.cos` and powers, which a release build computes eight
//! iterations of at once (roadmap 1.13.26 and 1.13.28): no result may show it.

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Loops of every length to 20 and of a few thousand, over ordinary arguments and the ones the
/// fast steps leave to the function of one number, in every lane; sums, whose order must not
/// change; and a sine and a cosine of one angle. Each array is printed as an exact checksum of
/// its values and their order.
const PROGRAM: &str = "\
import math


def mixed(values: Array[f64, 1]) -> f64:
    total = 0.0
    for i in range(len(values)):
        total = total * 0.75 + values[i]
    return total


def arguments(n: int) -> Array[f64, 1]:
    rare = Array([0.0, -0.0, 1.0e-300, 1.0e-9, 70000.0, -1.0e22, 706.9, -745.2, -720.5])
    x = Array.zeros(n, f64)
    for i in range(n):
        x[i] = (f64(i) * 0.6180339887498949) % 1.0 * 40.0 - 20.0
        if i % 11 == 10:
            x[i] = rare[(i // 11) % 9]
    return x


def show(n: int) -> None:
    x = arguments(n)
    out = Array.zeros(n, f64)
    for i in range(n):
        out[i] = 0.5 * math.exp(-0.5 * x[i])
    print(n, mixed(out))
    for i in range(n):
        out[i] = math.sin(x[i]) * 3.0
    print(mixed(out))
    for i in range(n):
        out[i] = math.cos(x[i] + 0.25)
    print(mixed(out))
    for i in range(n):
        out[i] = math.sin(x[i]) - 2.0 * math.cos(x[i])
    print(mixed(out))
    for i in range(n):
        out[i] = abs(x[i]) ** 0.23
    print(mixed(out))
    for i in range(n):
        out[i] = min(math.pow(x[i], 0.125 * x[n - 1 - i]), 1.0e9)
    print(out.sum())
    for i in range(n):
        out[i] = min(math.pow(abs(x[i]), 0.125 * x[n - 1 - i]), 1.0e9)
    print(mixed(out))
    total = 0.0
    for i in range(n):
        total += math.sin(x[i])
    largest = 0.0
    for i in range(n):
        if x[i] < 500.0 and x[i] > -500.0:
            largest = max(largest, math.exp(x[i]))
    print(total, largest)


def main() -> None:
    for n in range(20):
        show(n)
    show(4001)
    # Added in any other order, the large terms would swallow different small ones.
    total = 0.0
    for i in range(4000):
        size = 0.0
        if i % 4 == 0:
            size = 1.0e16
        elif i % 4 == 2:
            size = -1.0e16
        total += size + math.exp(0.0) * f64(i % 2)
    print(total)
";

/// The debug build, which vectorizes nothing, and the release build print the same digits.
#[test]
fn loops_of_eight_give_the_bits_of_one_at_a_time() {
    build_runtime();
    let directory = package("eight-lanes", &[("main.byn", PROGRAM)]).unwrap();
    let mut printed = Vec::new();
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
        assert!(ran.status.success(), "{}", stderr(&ran));
        printed.push(String::from_utf8(ran.stdout).unwrap());
    }
    assert!(printed[0].ends_with("\n1.0\n"), "{}", printed[0]);
    assert_eq!(printed[0], printed[1]);
}
