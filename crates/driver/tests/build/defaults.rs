//! Defaults that are not a literal or a constant, built and run: each evaluated at every call
//! that leaves its argument out, in the callee's module (decision 0027, roadmap 1.9.13), and
//! the error for one that names a generic class's type parameter (roadmap 1.9.894).

use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Builds the package `name` from `files`, runs it, and returns what it printed, after checking
/// that the build succeeded and the program printed nothing to standard error.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn output(name: &str, files: &[(&str, &str)]) -> io::Result<String> {
    let directory = package(name, files)?;
    let (built, program) = baryon_build(&directory)?;
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = Command::new(&program).output()?;
    assert_eq!(stderr(&ran), "");
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// A default array is fresh at each call, so the second `histogram(v)` starts from zeros, not
/// from what the first call added, as it would in Python. A default that calls a function
/// calls it again at each call that leaves the argument out, after the arguments passed, and
/// not at all when the argument is passed. Owned, borrowed and method parameters all work.
#[test]
fn computed_defaults_are_evaluated_at_each_call() {
    let program = "\
from math import sqrt

SCALE: Final = 3.0


def width() -> f64:
    print(\"width\")
    return 2.0


def histogram(values: Array[f64, 1], bins: Owned[Array[f64, 1]] = Array.zeros(4)) -> f64:
    bins[0] = bins[0] + values[0]
    return bins[0]


def drift(x: f64, dt: f64 = SCALE * width(), steps: i64 = 2) -> f64:
    return x + dt * f64(steps)


def total(buffer: Array[f64, 1] = Array.fill(3, 1.5)) -> f64:
    return buffer.sum()


class Grid(Struct):
    n: i64

    def spacing(self, length: f64 = sqrt(16.0)) -> f64:
        return length / f64(self.n)


def main():
    v = Array.fill(2, 5.0)
    print(histogram(v), histogram(v))
    print(drift(1.0, steps=1))
    print(drift(1.0, 0.5))
    print(total(), Grid(2).spacing())
";
    assert_eq!(
        output("computed-defaults", &[("main.byn", program)]).unwrap(),
        "5.0 5.0\nwidth\n7.0\n2.0\n4.5 2.0\n"
    );
}

/// A default names what its own module can see, a private constant and function included, even
/// when the caller is in another module. A default that raises raises from the call, and the
/// caller catches it.
#[test]
fn defaults_resolve_in_the_callee_module_and_may_raise() {
    let physics = "\
_BINS: Final = 3


def _fresh() -> Array[f64, 1]:
    return Array.zeros(_BINS)


def count(work: Owned[Array[f64, 1]] = _fresh()) -> i64:
    return len(work)
";
    let program = "\
import physics


class Negative(Exception):
    value: f64


def checked(x: f64) -> Raises[f64, Negative]:
    if x < 0.0:
        raise Negative(x)
    return x


def shifted(x: f64, y: f64 = checked(-1.0)) -> Raises[f64, Negative]:
    return x + y


def main():
    print(physics.count())
    try:
        print(shifted(1.0))
    except Negative as error:
        print(error.value)
    try:
        print(shifted(1.0, 2.0))
    except Negative:
        print(\"unreachable\")
";
    assert_eq!(
        output(
            "defaults-across-modules",
            &[("main.byn", program), ("physics.byn", physics)]
        )
        .unwrap(),
        "3\n-1.0\n3.0\n"
    );
}

/// A literal default of an optional parameter, `n: int | None = None` or `m: int | None = 5`,
/// arrives as the optional it is, borrowed or owned. The call that left `n` out used to pass an
/// uninitialized optional, so `n is not None` read garbage; `numpy.fft.irfft(x, n=None)` is the
/// signature `fft.irfft` needs.
#[test]
fn literal_defaults_of_optional_parameters_are_wrapped() {
    let program = "\
def pick(x: int, n: int | None = None, m: int | None = 5) -> int:
    length = 2 * x
    if n is not None:
        length = n
    if m is not None:
        length += m
    return length


def label(name: Owned[str | None] = None) -> str:
    if name is None:
        return \"unnamed\"
    return name


def main():
    print(pick(3), pick(3, 9), pick(3, None, None), label(), label(\"probe\"))
";
    assert_eq!(
        output("defaults-optional-literals", &[("main.byn", program)]).unwrap(),
        "11 14 6 unnamed probe\n"
    );
}

/// A left-out default of a type parameter's type, a number literal or `T`'s conversion of one,
/// is written at the type each call gives `T` (roadmap 1.7.18): an `f64`, an `int`, a
/// `complex128`, an `i32` through a generic struct's `__init__`, and the caller's own `U`
/// inside a generic caller, which each of its instances writes at its own number type.
#[test]
fn literal_defaults_of_a_type_parameter_take_each_calls_type() {
    let program = "\
class Scaler[T: Number](Struct):
    scale: T

    def __init__(self, x: T, scale: T = T(2)):
        self.scale = x * scale


def scaled[T: Number](x: T, k: T = T(1), shift: T = -1) -> T:
    return x * k + shift


def halved[T: Float](x: T, k: T = T(0.5)) -> T:
    return x * k


def outer[U: Number](x: U) -> U:
    s = Scaler(x)
    return scaled(x) + s.scale


def main():
    print(scaled(2.0), scaled(3), scaled(2.5, 2.0), scaled(complex(1.0, 1.0)))
    print(outer(4), outer(1.5), halved(3.0), halved(f32(3.0)))
    s = Scaler(1.5)
    t = Scaler(i32(4))
    print(s.scale, t.scale)
";
    assert_eq!(
        output("defaults-type-parameter-literals", &[("main.byn", program)]).unwrap(),
        "1.0 2 4.0 1j\n11 3.5 1.5 1.5\n3.0 8\n"
    );
}

/// A default of a generic class's method that names the class's type parameter,
/// `x: i64 = Holder[V]().count()`, is computed for the class of each call (roadmap 1.9.894,
/// Neon's issue #1352, and row 1.9.2288).
#[test]
fn a_default_may_name_the_class_type_parameter() {
    let program = "\
class Holder[T](Struct):
    xs: list[T]

    def __init__(self):
        self.xs = []

    def count(self) -> i64:
        return len(self.xs)


class Box[V](Struct):
    v: V

    def get(self, x: i64 = Holder[V]().count()) -> i64:
        return x

    def plain(self, y: i64 = len([1, 2])) -> i64:
        return y


def main():
    b = Box[f64](1.0)
    print(b.plain(), b.get(4), b.get())
";
    let printed = output("default-class-parameter", &[("main.byn", program)]).unwrap();
    assert_eq!(printed, "2 4 0\n");
}

/// A computed default of a generic function that a call leaves out is built for the types of that
/// call, a new value each time, and so is one that calls the program's own function (row
/// 1.9.2288).
#[test]
fn a_generic_function_computes_its_defaults() {
    let program = "\
def base() -> list[i64]:
    print(\"base\")
    return [7]


def gathered[T: Number](x: T, items: list[T] = [], step: T = T(1) + T(2)) -> list[T]:
    return items + [x, step]


def longest[T](x: T, others: list[i64] = base()) -> i64:
    return len(others)


class Scale[T: Number](Struct):
    by: T

    def times(self, x: T, offset: T = T(2) * T(5)) -> T:
        return self.by * x + offset


def main():
    print(gathered(1.5), gathered(2), gathered(2, [9]))
    print(longest(\"a\"), longest(1.0, [1, 2]))
    print(Scale(3).times(4), Scale(0.5).times(1.0, 0.25))
";
    let printed = output("default-generic-computed", &[("main.byn", program)]).unwrap();
    assert_eq!(printed, "[1.5, 3.0] [2, 3] [9, 2, 3]\nbase\n1 2\n22 0.75\n");
}
