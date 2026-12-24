//! When a value given to `_` is dropped, seen by running programs (decision 0113).

use super::examples::prints;
use std::io;

/// A value given to `_`, alone or in an unpacking, is dropped at once, as a call on its own
/// line drops its result; a loop's value is dropped before the next pass, and `with ... as _`
/// keeps its value for the block.
#[test]
fn a_value_given_to_an_unused_name_is_dropped_at_once() -> io::Result<()> {
    let program = "\
class Noisy(Struct):
    n: int

    def __del__(self: InOut[Self]):
        print(\"del\", self.n)

    def __enter__(self: Owned[Self]) -> Self:
        print(\"enter\", self.n)
        return self

    def __exit__(self):
        print(\"exit\", self.n)


class Three(Struct):
    k: int

    def __next__(self: InOut[Self]) -> Raises[Noisy, StopIteration]:
        if self.k == 13:
            raise StopIteration()
        self.k += 1
        return Noisy(self.k)


def risky(n: int) -> Raises[Noisy, ValueError]:
    if n > 1:
        raise ValueError(\"big\")
    return Noisy(n)


def pair() -> tuple[Noisy, tuple[int, Noisy]]:
    return (Noisy(2), (1, Noisy(3)))


def loops():
    for _ in Three(10):
        print(\"pass\")


def main():
    _ = Noisy(1)
    print(\"after one\")
    _, (k, _) = pair()
    print(\"after pair\", k)
    held = Noisy(4)
    _ = held
    print(\"after held\")
    with Noisy(5) as _:
        with Noisy(6) as _:
            print(\"in\")
    print(\"after with\")
    loops()
    print(\"after loops\")
    for i in range(3):
        try:
            _ = risky(i)
            _, _ = (risky(0), risky(i))
        except ValueError as _:
            print(\"caught\", i)
";
    let expected = "\
del 1
after one
del 2
del 3
after pair 1
del 4
after held
enter 5
enter 6
in
exit 6
exit 5
after with
pass
del 11
pass
del 12
pass
del 13
after loops
del 0
del 0
del 0
del 1
del 0
del 1
caught 2
del 6
del 5
";
    prints(
        "a_value_given_to_an_unused_name_is_dropped_at_once",
        program,
        expected,
    )
}

/// Each thread of a `prange` loop has its own `_`, of any type.
#[test]
fn unused_names_work_in_a_parallel_loop() -> io::Result<()> {
    let program = "\
def main():
    total = 0
    for i in prange(1000):
        for _ in range(2):
            total += 1
        _ = [i]
        _ = str(i)
    print(total)
    a = Array([1.0, 2.0, 3.0])
    _ = a[1:3].copy()
    print(a.sum())
";
    let expected = "\
2000
6.0
";
    prints("unused_names_work_in_a_parallel_loop", program, expected)
}
