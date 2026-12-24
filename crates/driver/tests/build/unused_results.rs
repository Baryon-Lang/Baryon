//! Results of several floats of which the caller uses only some, in release builds (issue #3127):
//! on x86-64 LLVM returns the third and fourth on a register stack that the caller must empty.

use super::{BARYON, package, stderr};
use std::io;
use std::process::Command;

/// `airy` gives four floats, from one of two functions too long to inline, and each loop uses the
/// first. With two floats a call left behind, the stack of eight is full after a few passes and
/// the values after that are NaN.
const PROGRAM: &str = r"
from special import airy


def main():
    n = 40
    x: Array[f64, 1] = Array.linspace(-20.0, 20.0, n)
    y: Array[f64, 1] = Array.zeros(n)
    z: Array[f64, 1] = Array.zeros(n)
    for i in prange(n):
        y[i] = airy(x[i])[0]
    for i in range(n):
        z[i] = airy(x[i])[0]
    wrong = 0
    for i in range(n):
        if y[i] != airy(x[i])[0] or z[i] != y[i]:
            wrong += 1
    print(wrong, y[0], z[39])
";

/// A release build gives every value, in a `prange` loop and in a plain one after it.
#[test]
fn a_result_that_is_not_used_leaves_nothing_behind() -> io::Result<()> {
    let directory = package("unused-results", &[("main.byn", PROGRAM)])?;
    let output = directory.join("program");
    let built = Command::new(BARYON)
        .args(["build", "--release"])
        .arg(directory.join("package"))
        .arg(&output)
        .output()?;
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = Command::new(&output).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "0 -0.1764061270779847 1.6916728686705404e-27\n"
    );
    Ok(())
}
