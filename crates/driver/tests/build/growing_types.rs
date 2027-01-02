//! Generic functions that call themselves with a larger type at every step (roadmap 1.9.2068,
//! issue #2011). The compiler makes one instance for each type, so `baryon build` ran until
//! memory was gone; the check now stops with an error at the call, and so does the build where the
//! check does not follow the calls so far (row 1.9.2288).

use super::{baryon_build, package, stderr};
use std::io;

/// What `baryon build` reports for `program`, which must not build.
fn refused(name: &str, program: &str) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, _) = baryon_build(&directory)?;
    assert!(!output.status.success(), "built");
    Ok(stderr(&output))
}

/// A function that calls itself with a tuple around its argument is an error at that call.
#[test]
fn a_function_that_calls_itself_with_a_larger_type_is_refused() {
    let program = "\
def nested[T: Copy](x: T, k: i64) -> i64:
    if k == 0:
        return 1
    return nested((x, k), k - 1)


def main():
    print(nested(1, 3))
";
    assert_eq!(refused("growing-function", program).unwrap(), REPORT);
}

/// The whole report of the first program.
const REPORT: &str = "\
error: `nested` is called with ever larger types, so compiling it would never end
 --> main.byn:4:12
  |
4 |     return nested((x, k), k - 1)
  |            ^^^^^^^^^^^^^^^^^^^^^ a larger type at every step
  = note: each type a generic function is called with is compiled on its own, before the program \
runs; pass a value of the same type at every step, such as a `list`

";

/// Two functions that call each other, one with a pair of its argument, whose type doubles at
/// each step, and a method of a generic struct, are errors too, each reported once.
#[test]
fn functions_that_call_each_other_and_methods_are_refused() {
    let pair = "\
def even[T: Copy](x: T, k: i64) -> i64:
    if k == 0:
        return 1
    return odd((x, x), k - 1)


def odd[T: Copy](x: T, k: i64) -> i64:
    if k == 0:
        return 0
    return even(x, k - 1)


def main():
    print(even(1, 3))
";
    let report = refused("growing-pair", pair).unwrap();
    assert!(
        report.starts_with("error: `odd` is called with ever larger types"),
        "{report}"
    );
    assert_eq!(report.matches("error:").count(), 1, "{report}");
    let method = "\
class Box[T: Copy](Struct, Copy):
    value: T

    def deep(self, k: i64) -> i64:
        if k == 0:
            return 1
        return Box(Box(self.value)).deep(k - 1)


def main():
    print(Box(1).deep(3))
";
    let report = refused("growing-method", method).unwrap();
    assert!(
        report.starts_with("error: `deep` is called with ever larger types"),
        "{report}"
    );
    assert_eq!(report.matches("error:").count(), 1, "{report}");
}

/// A chain of calls with larger types that ends still builds: 40 levels of `tuple`.
#[test]
fn a_chain_that_ends_builds() {
    let steps: Vec<String> = (1..=40)
        .map(|step| {
            let next = step - 1;
            format!("def step{step}[T: Copy](x: T) -> i64:\n    return step{next}((x, 1))\n")
        })
        .collect();
    let program = format!(
        "def step0[T: Copy](x: T) -> i64:\n    return 7\n\n\n{}\n\n\
         def main():\n    print(step40(1))\n",
        steps.join("\n\n")
    );
    let directory = package("growing-chain", &[("main.byn", &program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = std::process::Command::new(executable).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "7\n");
}

/// Two calls that grow the type in two ways make twice as many types at each step, which used
/// up the memory long before one was too large (roadmap 1.9.2073, issue #2032). The error is
/// the same, and comes once.
#[test]
fn a_function_whose_types_multiply_is_refused() {
    let program = "\
def grow[T: Copy](x: T, k: i64) -> i64:
    if k == 0:
        return 1
    return grow((x, 1), k - 1) + grow((x, 1.0), k - 1)


def main():
    print(grow(1, 3))
";
    let report = refused("growing-twofold", program).unwrap();
    assert!(
        report.starts_with("error: `grow` is called with ever larger types"),
        "{report}"
    );
    assert_eq!(report.matches("error:").count(), 1, "{report}");
}
