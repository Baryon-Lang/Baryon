//! Programs that call a type parameter's value through its trait (roadmap 1.9.2246): a method whose
//! arguments are left out takes the defaults of the type that implements the trait, as Python
//! does (issue #2729), and a value called through `__call__` runs that type's `__call__`
//! (issue #2903). The checker's messages are tested in `tests/traits.rs`.

use super::collections::prints_soundly;
use super::{baryon_build, package, stderr};
use std::io;

/// Defaults that differ between the trait and the types that implement it: numbers, text, a
/// list, one that is `Owned`, one that prints as it is made, one that raises, one taken in every
/// round of a loop, and those of a class function. Through a struct, a generic struct and a
/// struct that embeds the method.
#[test]
fn a_method_called_through_a_trait_takes_its_own_defaults() -> io::Result<()> {
    prints_soundly(
        "trait-defaults",
        include_str!("../fixtures/traits/defaults.byn"),
        include_str!("../fixtures/traits/defaults.txt"),
    )
}

/// An argument given by name after some that are left out: each default left out is still that of
/// the type that implements the trait, and what an unused default would own is never made.
#[test]
fn an_argument_by_name_follows_defaults_left_out() -> io::Result<()> {
    let printed = "sq\ndrop sq\ngiven\ndrop given\n".to_owned() + &"sq\ndrop sq\n".repeat(6);
    prints_soundly("trait-defaults-named", NAMED, &(printed + "551\n"))
}

/// The program of [`an_argument_by_name_follows_defaults_left_out`].
const NAMED: &str = "\
class Noisy(Struct):
    name: str

    def __del__(self: InOut[Self]):
        print(\"drop\", self.name)


class Shape(Protocol):
    def area(self, scale: int = 2, *, high: int = 1, what: Owned[Noisy] = Noisy(\"t\"), k: int = 0) -> int: ...


class Sq(Struct, Shape):
    n: int

    def area(self, scale: int = 5, *, high: int = 10, what: Owned[Noisy] = Noisy(\"sq\"), k: int = 7) -> int:
        print(what.name)
        return self.n * scale * high + k


def use[T: Shape](shape: T, xs: list[T]) -> int:
    total = shape.area(high=3) + shape.area(what=Noisy(\"given\")) + shape.area(k=1) + shape.area()
    for x in xs:
        total += x.area(k=x.area(2))
    return total


def main():
    print(use(Sq(1), [Sq(2), Sq(3)]))
";

/// A type whose method has no default where the trait's has one is a mistake only where a call
/// through the trait leaves that argument out: the build says so there, and a program without such
/// a call builds.
#[test]
fn a_default_the_implementing_type_lacks_is_reported_where_it_is_left_out() -> io::Result<()> {
    prints_soundly("trait-defaults-given", &lacking("4, 1"), "4\n")?;
    let directory = package("trait-defaults-lacking", &[("main.byn", &lacking(""))])?;
    let (output, _) = baryon_build(&directory)?;
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stderr(&output), LACKING);
    Ok(())
}

/// A program that calls `area` through the trait with `arguments`, where `Dot.area` has no default
/// for `scale`.
fn lacking(arguments: &str) -> String {
    format!(
        "\
class Shape(Protocol):
    def area(self, scale: int = 2, high: int = 1) -> int: ...


class Dot(Struct, Shape):
    def area(self, scale: int, high: int = 1) -> int:
        return scale * high


def through[T: Shape](shape: T) -> int:
    return shape.area({arguments})


def main():
    print(through(Dot()))
"
    )
}

/// What the build prints for `lacking("")`.
const LACKING: &str = "\
error: this call leaves out `scale`, which has no default in `Dot`
  --> main.byn:11:12
   |
11 |     return shape.area()
   |            ^^^^^^^^^^^^ `scale` is left out
  ::: main.byn:6:9
   |
 6 |     def area(self, scale: int, high: int = 1) -> int:
   |         ---- defined here
   = note: a call through a trait takes the defaults of the type that implements it: give `scale` a default there, or give the argument here

";

/// A value called by position, by name and with a whole number for its float, in a parallel loop
/// that only reads it, from a list and once `None` is ruled out; and one that its call changes,
/// lent as `InOut`.
#[test]
fn a_value_is_called_through_its_traits_call() -> io::Result<()> {
    prints_soundly("trait-calls", CALLED, "8.0 4950.0 15.0\n4.0\n1 2 [7, 8]\n")
}

/// The program of [`a_value_is_called_through_its_traits_call`].
const CALLED: &str = "\
class Fn(Protocol):
    def __call__(self, x: f64) -> f64: ...


class Counts(Protocol):
    def __call__(self: InOut[Self], k: int) -> int: ...


class Scale(Struct, Fn):
    by: f64

    def __call__(self, x: f64) -> f64:
        return self.by * x


class Meter(Struct, Counts):
    seen: list[int]

    def __call__(self: InOut[Self], k: int) -> int:
        self.seen.append(k)
        return len(self.seen)


def apply[F: Fn](f: F, x: f64) -> f64:
    return f(x) + f(x=x) + f(2)


def total[F: Fn](f: F) -> f64:
    s = 0.0
    for i in prange(100):
        s += f(f64(i))
    return s


def held[F: Fn](fs: list[F]) -> f64:
    return fs[0](3.0)


def either(f: Scale | None) -> f64:
    if f is None:
        return 0.0
    return apply(f, 1.0)


def count[T: Counts](g: InOut[T], k: int) -> int:
    return g(k)


def main():
    print(apply(Scale(2.0), 1.0), total(Scale(1.0)), held([Scale(5.0)]))
    print(either(Scale(1.0)))
    meter = Meter([])
    first = count(meter, 7)
    second = count(meter, 8)
    print(first, second, meter.seen)
";
