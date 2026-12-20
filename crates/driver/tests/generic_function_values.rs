//! A generic function passed as a value with its type arguments written, `scaled[T]`
//! (decision 0092, roadmap 1.7.38), end to end: a standard-library file of the test's own,
//! under `<std>/`, passes one, and each instance of the receiving function calls the matching
//! instance directly. A program's own file may not write the form.
//!
//! The library file takes the name `subprocess`, a public module no other library file
//! imports, so the program can import it: a file of another name is no module a program can
//! name.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::{Profile, Session};

/// A library that passes `scaled` with its type argument written: once for a concrete type,
/// once for the caller's own type parameter, and once to a local.
const LIBRARY: &str = "\
def scaled[T: Float](x: T, factor: T) -> T:
    return x * factor


def apply_to[T: Float](f: Callable[[T, T], T], x: T) -> T:
    return f(x, x)


def squared[T: Float](x: T) -> T:
    return apply_to(scaled[T], x)


def squared64(x: f64) -> f64:
    g = scaled[f64]
    return apply_to(g, x) + g(1.0, 0.0)
";

/// A package of `files` and its check: the rendered diagnostics joined by blank lines, empty
/// when there are none, or the reason a file could not be added.
fn session(files: &[(&str, &str)]) -> (Session, String) {
    let mut session = Session::new();
    for (path, text) in files {
        if let Err(error) = session.add_file(*path, *text) {
            return (session, error.to_string());
        }
    }
    let errors = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n");
    (session, errors)
}

#[test]
fn each_instance_calls_the_instance_it_was_given() {
    let program = "\
from subprocess import squared, squared64


def main():
    print(squared(3.0), squared(f32(2.0)), squared64(4.0))
";
    let (session, errors) = session(&[("<std>/subprocess.byn", LIBRARY), ("main.byn", program)]);
    assert_eq!(errors, "");
    let module = session
        .compile(None, Profile::Debug)
        .unwrap_or_else(|errors| format!("{errors:?}"));
    // One instance of `apply_to` per instance of `scaled` passed, each calling it directly.
    for (number, letter) in [("double", "64"), ("float", "32")] {
        let call = format!(
            "call {number} @\"<std>.subprocess.scaled[f{letter}]\"({number} %a2, {number} %a2)"
        );
        let instance = format!(
            "@\"<std>.subprocess.apply_to[f{letter}, <std>.subprocess.scaled[f{letter}]]\""
        );
        assert!(module.contains(&call), "{call}");
        assert!(module.contains(&instance), "{instance}");
    }
}

/// The form's errors: in a program's own file, with the wrong number of type arguments, with
/// one outside its bound, and as an instance whose signature does not fit the `Callable`.
#[test]
fn a_generic_function_value_is_checked() {
    let library = "\
def scaled[T: Float](x: T, factor: T) -> T:
    return x * factor


def apply(f: Callable[[f64, f64], f64]) -> f64:
    return f(1.0, 2.0)


def wrong() -> f64:
    a = apply(scaled[f64, f64])
    b = apply(scaled[i64])
    return a + b + apply(scaled[f32])
";
    let program = "\
from subprocess import scaled


def apply(f: Callable[[f64, f64], f64]) -> f64:
    return f(1.0, 2.0)


def main():
    print(apply(scaled[f64]))
";
    let (_, errors) = session(&[("<std>/subprocess.byn", library), ("main.byn", program)]);
    assert_eq!(
        errors,
        "\
error: `scaled` takes 1 type argument, found 2
  --> <std>/subprocess.byn:10:15
   |
10 |     a = apply(scaled[f64, f64])
   |               ^^^^^^^^^^^^^^^^ wrong number of arguments

error: `scaled` needs `T` to be a `Float`, found `i64`
  --> <std>/subprocess.byn:11:15
   |
11 |     b = apply(scaled[i64])
   |               ^^^^^^^^^^^ bound not satisfied

error: `f` has type `Callable[[f64, f64], f64]`, found `Callable[[f32, f32], f32]`
  --> <std>/subprocess.byn:12:26
   |
12 |     return a + b + apply(scaled[f32])
   |                          ^^^^^^^^^^^ type `Callable[[f32, f32], f32]`

error: a generic function with its type arguments, `scaled[...]`, is a value in the standard \
library only
 --> main.byn:9:17
  |
9 |     print(apply(scaled[f64]))
  |                 ^^^^^^^^^^^ not in a program's own file
  = note: Python cannot run this form on a function (decision 0092); pass a function that is not \
generic, which may call this one"
    );
}
