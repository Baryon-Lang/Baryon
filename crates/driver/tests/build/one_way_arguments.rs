//! Calls of functions with `/` and `*` in their parameters, built and run; the calls that are
//! errors are in `../one_way_arguments.rs`.

use super::images::printed;
use std::io;

/// A program with every right way to call such functions, and what it prints.
const PROGRAM: &str = "\
class Car(Struct):
    x: int

    def moved(self, by: int, /, *, twice: bool = False) -> int:
        return self.x + (2 * by if twice else by)

    def __call__(self, a: int, /, *, b: int = 2) -> int:
        return a * b + self.x


def less(a: int, /, b: int, *, scale: int) -> int:
    return (a - b) * scale


def half(a: int = 8, *, by: int) -> int:
    return a // by


def shifted(a: int, *, by: int = 1) -> int:
    return a + by


def larger[T: Number](a: T, /, *, by: T) -> T:
    return a + by


def applied(g: Callable[[int], int]) -> int:
    return g(5)


def main():
    print(less(5, 2, scale=10), less(5, scale=1, b=1))
    print(Car(1).moved(2), Car(1).moved(2, twice=True), Car(1)(3), Car(1)(3, b=4))
    print(half(by=2), half(9, by=3), larger(1.5, by=2.0))
    g = shifted
    print(applied(shifted), g(6))
";

/// Prints what Python prints for the same calls.
#[test]
fn one_way_arguments_reach_their_parameters() -> io::Result<()> {
    assert_eq!(
        printed("one-way-arguments", PROGRAM, &[])?,
        "30 4\n3 5 7 13\n4 3 3.5\n6 7\n"
    );
    Ok(())
}
