//! A function a call receives, handed on to a function value and its extra arguments (decision
//! 0095, roadmap 1.7.39), built and run: a tuple that holds a module-level function, called
//! through an index or spread into a call, and a function passed as a value that takes a
//! `Callable` itself, compiled once per function the call through the value passes. Before, the
//! LLVM backend refused both. The standard library's generic form, `residual[M]`, is tested in
//! `tests/forwarded_function_values.rs`.

use super::examples::prints;
use super::{baryon_build, package, stderr};

/// A driver that spreads its extra arguments into the callback, as the minimizers do, given two
/// different functions in turn, then a tuple's function called through an index.
const SPREAD: &str = "\
def square(x: f64) -> f64:
    return x * x


def cube(x: f64) -> f64:
    return x * x * x


def drive[*Ts](fun: Callable[[f64, *Ts], f64], args: tuple[*Ts]) -> f64:
    return fun(2.0, *args)


def residual(x: f64, scale: f64, tie: Callable[[f64], f64]) -> f64:
    return tie(x) * scale


def main():
    print(drive(residual, (3.0, square)), drive(residual, (1.0, cube)))
    t = (square, 2.0)
    print(t[0](3.0), t[1])
";

#[test]
fn a_function_in_a_tuple_is_called_directly() {
    prints("forwarded-callables-spread", SPREAD, "12.0 8.0\n9.0 2.0\n").unwrap();
}

/// A fit that hands the tie it received on to the residual function, through the extra
/// arguments, as the model fitters do: the tie changes a struct in place.
const TIE: &str = "\
class Line(Struct, Copy):
    slope: f64
    intercept: f64


def same(line: InOut[Line]) -> None:
    line.intercept = line.slope


def drive[*Ts](fun: Callable[[f64, *Ts], f64], args: tuple[*Ts]) -> f64:
    return fun(2.0, *args)


def residual(x: f64, line: Line, tied: Callable[[InOut[Line]], None]) -> f64:
    changed = Line(line.slope, line.intercept)
    tied(changed)
    return changed.slope * x + changed.intercept


def fit(line: Line, tied: Callable[[InOut[Line]], None]) -> f64:
    return drive(residual, (line, tied))


def main():
    print(fit(Line(1.5, 0.0), same))
";

#[test]
fn a_received_tie_reaches_the_residual() {
    prints("forwarded-callables-tie", TIE, "4.5\n").unwrap();
}

/// A function value that takes a `Callable`, called with the function its caller received.
const FORWARD: &str = "\
def square(x: f64) -> f64:
    return x * x


def residual(x: f64, tie: Callable[[f64], f64]) -> f64:
    return tie(x) + 1.0


def drive(fun: Callable[[f64, Callable[[f64], f64]], f64], tie: Callable[[f64], f64]) -> f64:
    return fun(2.0, tie)


def main():
    print(drive(residual, square))
";

#[test]
fn a_function_value_takes_the_function_it_is_called_with() {
    prints("forwarded-callables-forward", FORWARD, "5.0\n").unwrap();
}

/// Two `Callable` parameters of one signature, given different functions, put in one tuple: the
/// instance's types cannot say which item holds which, so the build reports it.
#[test]
fn two_received_functions_in_one_tuple_are_reported() {
    let program = "\
def square(x: f64) -> f64:
    return x * x


def cube(x: f64) -> f64:
    return x * x * x


def drive[*Ts](fun: Callable[[f64, *Ts], f64], args: tuple[*Ts]) -> f64:
    return fun(2.0, *args)


def residual(x: f64, f: Callable[[f64], f64], g: Callable[[f64], f64]) -> f64:
    return f(x) - g(x)


def both(f: Callable[[f64], f64], g: Callable[[f64], f64]) -> f64:
    return drive(residual, (f, g))


def main():
    print(both(square, cube))
";
    let directory = package("forwarded-callables-two", &[("main.byn", program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    assert!(
        stderr(&output).starts_with(
            "error: the LLVM backend does not compile values of type `Callable[[f64], f64]` yet\n"
        ),
        "{}",
        stderr(&output)
    );
}
