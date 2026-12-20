//! A function the standard library received, handed on to a generic function value (decision
//! 0095, roadmap 1.7.39), end to end: a library file of the test's own, under `<std>/`, passes
//! `residual[T]`, a generic function that takes a `Callable` itself, to a driver that calls it
//! with a tuple of extra arguments holding the function, as the fitters hand a parameter tie to
//! the minimizers. Each function passed gets its own instance, called directly.
//!
//! The library file takes the name `subprocess`, a public module no other library file
//! imports, so the program can import it (as in `generic_function_values.rs`).
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::{Profile, Session};

/// A library with a driver that spreads its extra arguments into the call, a residual that
/// takes a tie, and a fit that hands its own received tie on to both.
const LIBRARY: &str = "\
def drive[T: Float, *Ts](fun: Callable[[T, *Ts], T], x: T, args: tuple[*Ts]) -> T:
    return fun(x, *args) + fun(x + x, *args)


def residual[T: Float](x: T, scale: T, tie: Callable[[T], T]) -> T:
    return tie(x) * scale


def fit[T: Float](x: T, tie: Callable[[T], T]) -> T:
    return drive(residual[T], x, (x, tie))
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
fn each_tie_gets_an_instance_of_the_residual() {
    let program = "\
from subprocess import fit


def square(x: f64) -> f64:
    return x * x


def cube(x: f64) -> f64:
    return x * x * x


def main():
    print(fit(3.0, square), fit(3.0, cube))
";
    let (session, errors) = session(&[("<std>/subprocess.byn", LIBRARY), ("main.byn", program)]);
    assert_eq!(errors, "");
    let module = session
        .compile(None, Profile::Debug)
        .unwrap_or_else(|errors| format!("{errors:?}"));
    for tie in ["square", "cube"] {
        let instance = format!("@\"<std>.subprocess.residual[f64, main.{tie}]\"");
        assert!(module.contains(&instance), "{instance}\n{module}");
    }
}

/// A tuple's type names the function it holds, so a tuple that holds another function of the
/// same signature is another type: assigning one to a variable that held the other and putting
/// both in one list are errors that name the two functions, and a function cannot return a
/// tuple that holds one (decisions 0026 and 0095).
#[test]
fn tuples_of_different_functions_are_different_types() {
    let program = "\
def sq(x: f64) -> f64:
    return x * x


def cube(x: f64) -> f64:
    return x * x * x


def made():
    return (sq, 1.0)


def main():
    t = (sq, 1.0)
    t = (cube, 2.0)
    ts = [(sq, 1.0), (cube, 2.0)]
    print(t[0](2.0), ts[0][1])
";
    let (_, errors) = session(&[("main.byn", program)]);
    assert_eq!(errors, TUPLE_ERRORS);
}

/// What [`tuples_of_different_functions_are_different_types`] reports.
const TUPLE_ERRORS: &str = "\
error: this function has no return type, so it cannot return `tuple[Callable[[f64], f64], f64]`
  --> main.byn:10:12
   |
10 |     return (sq, 1.0)
   |            ^^^^^^^^^ returns a value
   = note: a function, or a tuple that holds one, cannot be returned in version 0 (decision \
0026); return what it computes

error: `t` has type `tuple[Callable[[f64], f64], f64]`, so it cannot hold \
`tuple[Callable[[f64], f64], f64]`
  --> main.byn:15:9
   |
15 |     t = (cube, 2.0)
   |         ^^^^^^^^^^^ type `tuple[Callable[[f64], f64], f64]`
   = note: `sq` and `cube` are different functions, and which function a value holds must be \
known when compiling (decision 0026)

error: list items must share one type, found `tuple[Callable[[f64], f64], f64]` and \
`tuple[Callable[[f64], f64], f64]`
  --> main.byn:16:22
   |
16 |     ts = [(sq, 1.0), (cube, 2.0)]
   |                      ^^^^^^^^^^^ a different type
   = note: `sq` and `cube` are different functions, and which function a value holds must be \
known when compiling (decision 0026)";
