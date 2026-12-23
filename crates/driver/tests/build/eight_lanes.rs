//! Loops of `math.exp`, `math.sin` and `math.cos`, which a release build computes eight
//! iterations of at once (roadmap 1.13.26): no result may show it.

use super::{BARYON, build_runtime, package, panic_report, stderr};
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

/// The mathematics of [`PROGRAM`] in `prange` loops, whose chunks are loops too (roadmap 2.20): one
/// to each chunk and several, from a start, with a step, and into a sum. Each iteration's list,
/// text and `continue` end with it, and the last loop fails at one index inside a chunk when
/// there are enough.
const PARALLEL: &str = "\
import math
import sys


def fill(x: Array[f64, 1], out: InOut[Array[f64, 1]], first: int) -> f64:
    total = 0.0
    for i in prange(first, len(x)):
        y = math.exp(-0.5 * x[i])
        out[i] = y
        total += y * math.cos(x[i])
    for i in prange(first, len(x), 3):
        out[i] = out[i] + math.sin(x[len(x) - 1 - i])
    return total


def pieces(x: Array[f64, 1], out: InOut[Array[f64, 1]]) -> int:
    letters = 0
    for i in prange(len(x)):
        if i % 5 == 3:
            continue
        kept = [x[i]]
        if i % 2 == 0:
            kept.append(1.0)
        word = f\"{i}\"
        letters += len(word) + len(kept)
        out[i] = sum(kept)
    return letters


def main() -> Raises[None, ValueError]:
    n = int(sys.argv[1])
    x = Array.zeros(n, f64)
    for i in range(n):
        x[i] = (f64(i) * 0.6180339887498949) % 1.0 * 40.0 - 20.0
    out = Array.zeros(n, f64)
    for first in range(3):
        total = fill(x, out, first)
        print(total, out.sum())
    letters = pieces(x, out)
    print(letters, out.sum())
    places = Array.zeros(n, int)
    if n > 2000:
        places[2000] = -n - 1
    for i in prange(n):
        out[i] = math.exp(x[places[i]])
    print(out.sum())
";

/// A `prange` loop of `exp` computes eight iterations at once too, prints the digits of the debug
/// build, whatever the number of iterations, and fails at the same index with the same message.
#[test]
fn parallel_loops_of_eight_give_the_bits_of_one_at_a_time() {
    build_runtime();
    let directory = package("eight-lanes-parallel", &[("main.byn", PARALLEL)]).unwrap();
    let mut ran = Vec::new();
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
        // The function of eight numbers is in the program only when a loop asks for it.
        let bytes = std::fs::read(&executable).unwrap();
        let eight = b"baryon_exp_f64x8";
        assert!(bytes.windows(eight.len()).any(|held| held == eight));
        let runs = ["1", "7", "1023", "1999", "5000"].map(|count| {
            let ran = Command::new(&executable).arg(count).output().unwrap();
            (
                ran.status.code(),
                String::from_utf8(ran.stdout.clone()).unwrap(),
                panic_report(&ran),
            )
        });
        ran.push(runs);
    }
    assert_eq!(ran[0], ran[1]);
    let [.., ordinary, failed] = &ran[1];
    assert_eq!((ordinary.0, ordinary.2.as_str()), (Some(0), ""));
    assert_eq!(failed.0, Some(101));
    let message = "panic: index -5001 is out of range for dimension 0 of length 5000";
    assert!(failed.2.starts_with(message), "{}", failed.2);
}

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
