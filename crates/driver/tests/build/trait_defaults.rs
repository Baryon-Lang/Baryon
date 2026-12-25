//! Programs that call a type parameter's value through its trait (roadmap 1.9.2246): a method whose
//! arguments are left out takes the defaults of the type that implements the trait, as Python
//! does (issue #2729), and a value called through `__call__` runs that type's `__call__`
//! (issue #2903). The checker's messages are tested in `tests/traits.rs`.

use super::collections::prints_soundly;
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
