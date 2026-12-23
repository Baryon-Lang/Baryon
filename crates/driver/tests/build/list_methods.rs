//! `xs.sort()`, `xs.reverse()` and `xs.count(value)`, and arrays made from a shape held in a
//! tuple (roadmap 1.7.48). Every expected text is what Python, or `NumPy`, prints for the same
//! program, except where a NaN is sorted, which goes last (language reference, "Lists").

use super::examples::prints;

/// The three methods on numbers, text, structs, optionals and lists, through a field, a dict, an
/// element and an `InOut` parameter, and on an empty list.
const METHODS: &str = "\
import math


class Cat(Struct):
    name: str


class Holder(Struct):
    xs: list[int]

    def tidy(self: InOut[Self]) -> None:
        self.xs.sort()


def turn(xs: InOut[list[str]]) -> None:
    xs.reverse()


def maybe(k: int) -> str | None:
    return None if k == 0 else f\"n{k}\"


def main():
    xs = [3, 1, 2, 1]
    xs.sort()
    print(xs, xs.count(1), xs.count(9), xs.count(1.0))
    xs.sort(reverse=True)
    print(xs)
    words = [f\"b{1}\", f\"a{2}\", \"c\"]
    words.sort()
    turn(words)
    print(words, words.count(\"c\"), words.count(f\"a{2}\"))
    h = Holder([5, 4])
    h.tidy()
    h.xs.reverse()
    h.xs.reverse()
    print(h.xs)
    cats = [Cat(f\"x{k}\") for k in range(3)]
    cats.reverse()
    for cat in cats:
        print(cat.name)
    floats = [math.nan, 2.5, -1.0]
    floats.sort()
    print(floats, floats.count(math.nan))
    names = [maybe(0), maybe(1), maybe(0)]
    print(names.count(None), names.count(\"n1\"), [(1, 2), (1, 2)].count((1, 2)))
    names.reverse()
    print(names)
    empty: list[int] = []
    empty.sort()
    empty.reverse()
    print(empty, empty.count(1))
    table = {\"k\": [[2, 1], [3]]}
    table[\"k\"][0].sort()
    table[\"k\"].reverse()
    print(table, table[\"k\"].count([3]))
    narrow: list[f32] = [0.1, 0.2]
    print(narrow.count(0.1))
";

#[test]
fn lists_are_sorted_turned_round_and_counted() {
    prints(
        "list-methods",
        METHODS,
        "\
[1, 1, 2, 3] 2 0 2
[3, 2, 1, 1]
['c', 'b1', 'a2'] 1 1
[4, 5]
x2
x1
x0
[-1.0, 2.5, nan] 0
2 1 2
[None, 'n1', None]
[] 0
{'k': [[3], [1, 2]]} 1
1
",
    )
    .unwrap();
}

/// Shapes read off another array, held in a variable and given by a call, which runs once.
const SHAPES: &str = "\
def size(n: int) -> tuple[int, int]:
    print(\"size\", n)
    return (n, 2)


def like(a: Array[f64, 3]) -> Array[f64, 3]:
    return Array.zeros(a.shape)


def main():
    a = Array.ones((2, 3))
    held = (3, 1)
    narrow: tuple[u8, i32] = (2, 2)
    print(Array.zeros(a.shape), Array.fill(held, 7))
    print(Array.zeros(narrow).shape, Array.ones(Array([1, 2]).shape), Array.zeros(a.T.shape).shape)
    print(Array.zeros(size(2), dtype=bool).shape, like(Array.ones((1, 2, 3))).shape)
";

#[test]
fn arrays_are_made_from_a_held_shape() {
    prints(
        "held-shapes",
        SHAPES,
        "\
[[0. 0. 0.]
 [0. 0. 0.]] [[7]
 [7]
 [7]]
(2, 2) [1. 1.] (3, 2)
size 2
(2, 2) (1, 2, 3)
",
    )
    .unwrap();
}
