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

/// Functions of a program's own, `steps` standing for arithmetic too long to inline: `either`
/// passes on the results of another, of which its callers use the first.
const OWN_FUNCTIONS: &str = r"
import math


def near(x: f64) -> tuple[f64, f64, f64, f64]:
    a = x
    b = 1.0 - x
{steps}    return a, b, a + b, a - b


def far(x: f64) -> tuple[f64, f64, f64, f64]:
    a = x
    b = 1.0 + x
{steps}    return a, b, a * b, a - b


def either(x: f64) -> tuple[f64, f64, f64, f64]:
    a = x
    b = x * x
{steps}    if a + b < 1.0:
        return near(x)
    return far(x)


def main():
    total = 0.0
    for i in range(40):
        total += either(i * 0.05)[0]
    for i in range(40):
        total -= either(i * 0.05)[0]
    print(abs(total) < 1.0e-9)
    for x in [0.25, 0.75]:
        a, b, c, d = near(x)
        print(c == a + b, d == a - b)
        a, b, c, d = far(x)
        print(c == a * b, d == a - b)
";

/// What a release build of `program` prints.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let output = directory.join("program");
    let built = Command::new(BARYON)
        .args(["build", "--release"])
        .arg(directory.join("package"))
        .arg(&output)
        .output()?;
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = Command::new(&output).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// A release build gives every value, in a `prange` loop and in a plain one after it.
#[test]
fn a_result_that_is_not_used_leaves_nothing_behind() -> io::Result<()> {
    assert_eq!(
        printed("unused-results", PROGRAM)?,
        "0 -0.1764061270779847 1.6916728686705404e-27\n"
    );
    Ok(())
}

/// The same for functions of the program's own, whose four results are right after calls that
/// used one of them.
#[test]
fn four_results_are_right_after_calls_that_use_one() -> io::Result<()> {
    let steps = (0..14).map(|step| {
        format!(
            "    a = a * 0.{step:02}1 + math.sin(b + {step}.5)\n    \
             b = b * 0.5 + math.cos(a * 0.{}) - a * 0.01\n",
            step + 11
        )
    });
    let steps = steps.collect::<Vec<_>>().concat();
    assert_eq!(
        printed(
            "unused-results-own",
            &OWN_FUNCTIONS.replace("{steps}", &steps)
        )?,
        "True\n".to_owned() + &"True True\n".repeat(4)
    );
    Ok(())
}
