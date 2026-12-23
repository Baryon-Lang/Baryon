//! Comparisons of tuples and of lists (roadmap 1.7.47): `==`, `!=`, the four orders, `in` on a
//! tuple and on a list of tuples or lists, and `min` and `max` of a tuple. Every expected text
//! is what Python prints for the same program.

use super::examples::prints;

/// `==`, `!=` and the orders on tuples and lists: shapes, items of several types, lengths that
/// differ, nested ones, optionals of one, and a chain whose operands run once.
const COMPARED: &str = "\
class Color(Enum):
    RED = 1
    BLUE = 2


def maybe(k: int) -> tuple[int, int] | None:
    return None if k == 0 else (k, 2)


def pair(n: int) -> tuple[str, int]:
    print(\"pair\", n)
    return (f\"p{n}\", n)


def main():
    a = Array.zeros((3, 4))
    b = Array.ones((3, 4))
    print(a.shape == b.shape, a.shape != (3, 5), (3, 4) == a.shape, a.shape == (3, 4, 1))
    print((1, \"a\", 2.5) == (1, \"a\", 2.5), (1, \"a\") < (1, \"b\"), (2, \"a\") <= (1, \"b\"))
    print((1, 2) < (1, 2, 3), (1, 2, 3) < (1, 2), (1, 2) <= (1, 2), (1, 2) > (1, 2))
    print((Color.RED, True) == (Color.RED, True), (Color.RED, True) == (Color.BLUE, True))
    xs = [3, 1, 2]
    print(xs == [3, 1, 2], xs != xs, xs == [3, 1], xs == [], [] == xs)
    print(xs < [3, 2], xs > [3, 1], xs <= xs, xs < [])
    nested = [[1, 2], [3]]
    print(nested == [[1, 2], [3]], nested < [[1, 3]], ((1, 2), 3) == ((1, 2), 4))
    print(maybe(0) == None, maybe(0) == (1, 2), maybe(1) == (1, 2), maybe(0) == maybe(0))
    words: list[str | None] = [None, \"b\"]
    print(words == [None, \"b\"], words == [\"a\", \"b\"], words == words)
    print(pair(1) < pair(2) < pair(3), pair(2) == (\"p2\", 2))
    same = xs == [3, 1, 2]
    i = 0
    while (i, i) < (3, 0):
        i += 1
    print(same, i, [p for p in [(1, 2), (3, 4)] if p != (1, 2)])
";

#[test]
fn tuples_and_lists_compare_item_by_item() {
    prints(
        "compared-sequences",
        COMPARED,
        "\
True True True False
True True False
True False True False
True False
True False False False False
True True True False
True True False
True False True True
True False True
pair 1
pair 2
pair 3
pair 2
True True
True 3 [(3, 4)]
",
    )
    .unwrap();
}

/// `in` and `not in` on a tuple, whose items may be of several types or `None`, and on lists of
/// tuples and of lists; and `min` and `max` of a tuple, as of its items written as arguments.
const FOUND: &str = "\
def maybe(k: int) -> str | None:
    return None if k == 0 else f\"a{k}\"


def loud(k: int) -> int:
    print(\"loud\", k)
    return k


def main():
    t = (1, \"x\", 2.5)
    print(1 in t, \"x\" in t, 2.5 in t, \"y\" in t, 7 not in t, 1.0 in t)
    m = (maybe(0), maybe(1), 3)
    print(None in m, \"a1\" in m, \"a2\" in m, maybe(0) in m, maybe(1) in m, maybe(0) in (maybe(1), 2))
    named = [(\"a\", 1), (\"b\", 2)]
    print((\"b\", 2) in named, (\"b\", 3) not in named, [3] in [[1, 2], [3]], [1] in [[1, 2]])
    print(loud(2) in (loud(1), loud(2), loud(3)), 1 in ())
    print(max((3, 1, 2)), min((2.5, 1.5)), max(Array.zeros((3, 4)).shape), min((7,)))
";

#[test]
fn items_are_found_in_tuples_and_lists_of_tuples() {
    prints(
        "sequence-items",
        FOUND,
        "\
True True True False True True
True True False True True False
True True True False
loud 2
loud 1
loud 2
loud 3
True False
3 1.5 4 7
",
    )
    .unwrap();
}

/// Numbers written beside a tuple or a list take the types of its items, as the number of
/// `x == 0.1` takes that of `x`; `in` compares by value, and a NaN equals nothing, itself
/// included, in a tuple as elsewhere (language reference, \"Differences from Python\").
const LITERALS: &str = "\
import math


def main():
    pixel: tuple[u8, u8, u8] = (255, 0, 0)
    print(pixel == (255, 0, 0), (255, 0, 1) == pixel, pixel < (255, 1, 0))
    print(pixel in [(1, 2, 3), (255, 0, 0)], pixel in [(300, 0, 0)], 300 in pixel, 255 in pixel)
    x = f32(0.1)
    print(x in (0.1, 0.2), (x, 1) == (0.1, 1), 0.1 in (x, x), [x, x] == [0.1, 0.1])
    print((x, x) in [(0.1, 0.1)], x in (f64(x), 5), x in (f64(0.1), 5))
    big = u64(9223372036854775807) * 2 + 1
    print((1, 2) == (1.0, 2.0), big in (-1, 1), -1 in (u64(1), u8(255)))
    t = (math.nan, 1.0)
    print(t == t, t != t, math.nan in t)
";

#[test]
fn literals_take_the_types_of_the_items() {
    prints(
        "sequence-literals",
        LITERALS,
        "\
True False True
True False False True
True True True True
True True False
True False False
False True False
",
    )
    .unwrap();
}
