//! `prange` loops of `math.exp`, `math.sin` and `math.cos`: a chunk of iterations is a loop, which
//! a release build computes eight iterations of at once (roadmap 2.20). No result may show it.

use super::{BARYON, build_runtime, package, panic_report, stderr};
use std::process::Command;

/// Loops of `math.exp`, `math.sin` and `math.cos` under `prange`, whose chunks are loops too (roadmap 2.20): one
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
    // The function of eight numbers is in the module only when a loop asks for it. The program is
    // no place to look: a Mac's linker leaves its name out once every call is inlined.
    let mut session = driver::Session::new();
    session.add_file("main.byn", PARALLEL).unwrap();
    let module = session.compile(None, driver::Profile::Release).unwrap();
    assert!(module.contains("@baryon_exp_f64x8"));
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
