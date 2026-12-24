//! Generic functions whose bodies hold a form that each instance compiles in its own way
//! (roadmap 1.7.32): `==`, `!=` and `in` on any `T`, and `<`, `min`, `sorted`, `//` and the like
//! on a `T: Number`. Each program prints what CPython 3.13 prints for the same text. The errors
//! are in `generic_instances.rs`, one directory up.

use super::examples::prints;

/// `==`, `!=`, `in`, `not in`, `index` and `count` on values of an unbounded `T`: numbers, text,
/// tuples, lists and structs with an `__eq__`, each compared as its own type is.
#[test]
fn values_of_any_type_compare() {
    prints(
        "generic-instances-equal",
        "\
class Angle(Struct):
    degrees: int

    def __eq__(self, other: Self) -> bool:
        return self.degrees % 360 == other.degrees % 360


def same[T](a: T, b: T) -> bool:
    return a == b


def differ[T](a: T, b: T) -> bool:
    return a != b


def found[T](xs: list[T], x: T) -> tuple[bool, bool, int]:
    return (x in xs, x not in xs, xs.count(x))


def place[T](xs: list[T], x: T) -> int:
    for i, item in enumerate(xs):
        if item == x:
            return i
    return -1


def given[T](a: T | None, b: T) -> bool:
    if a is None:
        return False
    return a == b


def main():
    print(same(1, 1), same(1.5, 2.5), same(1j, 1j), same(True, False))
    print(same(\"ab\", \"a\" + \"b\"), same((1, \"a\"), (1, \"b\")), same([1, 2], [1, 2]))
    print(same(Angle(10), Angle(370)), differ(Angle(10), Angle(20)))
    print(differ(\"a\", \"a\"), differ([\"a\"], [\"b\"]))
    print(found([1, 2, 1], 1), found([\"x\", \"y\"], \"z\"), found([(1, \"a\")], (1, \"a\")))
    print(place([\"a\", \"b\"], \"b\"), place([0.5], 1.5), place([Angle(1)], Angle(361)))
    print(given(\"a\", \"a\"), given(None, 3), given(4, 3))
",
        "\
True False True False
True False True
True True
False True
(True, False, 2) (False, True, 0) (True, False, 1)
1 -1 0
True False False
",
    )
    .unwrap();
}

/// Under `Number`, a function orders, divides and rounds down as the number type of each call
/// does: a whole number checks its divisor and a float follows Python's float rules.
#[test]
fn numbers_of_any_type_order_and_divide() {
    prints(
        "generic-instances-numbers",
        "\
def clamp[T: Number](x: T, low: T, high: T) -> T:
    return max(low, min(x, high))


def positive[T: Number](x: T) -> T:
    return max(x, 0)


def spread[T: Number](xs: list[T]) -> T:
    return max(xs) - min(xs)


def middle[T: Number](xs: list[T]) -> T:
    return sorted(xs)[len(xs) // 2]


def total[T: Number](xs: list[T]) -> T:
    return sum(xs)


def parts[T: Number](a: T, b: T) -> tuple[T, T, T]:
    return (a // b, a % b, abs(a))


def reduced[T: Number](a: T, b: T) -> T:
    left = a
    left //= b
    left %= b
    return left


def gcd[T: Number](a: T, b: T) -> T:
    if b == 0:
        return a
    return gcd(b, a % b)


def ratio[T: Number](a: T, b: T) -> T:
    return a * b ** -1


def main():
    print(ratio(1j, 2j), ratio(3 + 1j, 1 - 2j), ratio(1.0, 4.0))
    print(clamp(5, 0, 3), clamp(-1.5, 0.0, 1.0), positive(-3), positive(2.5))
    print(spread([4, -1, 7]), spread([0.5, 2.25]), middle([3, 1, 2]), middle([2.5, 0.5, 1.5]))
    print(total([1, 2, 3]), total([0.1, 0.2, 0.3]))
    print(parts(-7, 2), parts(-7.5, 2.0), parts(7, -2))
    print(reduced(47, 6), reduced(47.5, 6.0), gcd(48, 36), gcd(7.5, 2.5))
",
        "\
(0.5+0j) (0.20000000000000007+1.4000000000000001j) 0.25
3 0.0 0 2.5
8 1.75 2 1.5
6 0.6
(-4, 1, 7) (-4.0, 0.5, 7.5) (-4, -1, 7)
1 1.0 12 2.5
",
    )
    .unwrap();
}

/// The forms with more to them follow the type of each call too: `default=`, tuples that hold a
/// `T`, `divmod`, `sum` of a generator, and a key whose type is a parameter.
#[test]
fn defaults_tuples_and_keys_follow_the_type() {
    prints(
        "generic-instances-keys",
        "\
def smallest[T: Number](xs: list[T]) -> T | None:
    return min(xs, default=None)


def last[T: Number](x: T, y: T) -> int:
    return max([(x, 1), (y, 2)])[1]


def split[T: Number](a: T, b: T) -> tuple[T, T]:
    return divmod(a, b)


def squares[T: Number](xs: list[T]) -> T:
    return sum(x * x for x in xs)


def ordered[T: Number](xs: list[T]) -> list[tuple[T, int]]:
    return sorted([(x, i) for i, x in enumerate(xs)], reverse=True)


def arranged[T, K: Number](xs: list[T], key: Callable[[T], K]) -> list[T]:
    return sorted(xs, key=key)


def from_three(x: int) -> float:
    return abs(x - 3.25)


def length(x: str) -> int:
    return len(x)


def main():
    print(smallest([3, 1, 2]), smallest([2.5, 0.5]), last(1, 2), last(2.5, 0.5))
    print(split(-7, 2), split(7.5, 2.0), squares([1, 2, 3]), squares([0.5, 1.5]))
    print(ordered([2, 3, 2]), ordered([0.5, 1.5]))
    print(arranged([1, 2, 3, 4], from_three), arranged([\"ccc\", \"a\", \"bb\"], length))
",
        "\
1 0.5 2 1
(-4, 1) (3.0, 1.5) 14 2.5
[(3, 1), (2, 2), (2, 0)] [(1.5, 1), (0.5, 0)]
[3, 4, 2, 1] ['a', 'bb', 'ccc']
",
    )
    .unwrap();
}

/// The methods of a generic struct, a generic function that calls another, and one that takes a
/// function compile each instance the same way.
#[test]
fn methods_and_nested_calls_compile_per_instance() {
    prints(
        "generic-instances-nested",
        "\
class Bag[T](Struct):
    items: list[T]

    def has(self, x: T) -> bool:
        return x in self.items

    def matches(self, other: Self) -> bool:
        return self.items == other.items


class Samples[T: Number](Struct):
    values: list[T]

    def top(self) -> T:
        return max(self.values)


def distinct[T](xs: list[T]) -> list[T]:
    kept: list[T] = []
    for x in xs:
        if x not in kept:
            kept.append(x.copy())
    return kept


def shared[T](xs: list[T], ys: list[T]) -> int:
    n = 0
    for x in distinct(xs):
        if x in ys:
            n += 1
    return n


def maps[T, U](f: Callable[[T], U], x: T, wanted: U) -> bool:
    return f(x) == wanted


def shout(text: str) -> str:
    return text + \"!\"


def holds[K, V](rows: list[tuple[K, V]], key: K, value: V) -> bool:
    return (key.copy(), value.copy()) in rows


def main():
    bag = Bag([\"a\", \"b\"])
    print(bag.has(\"b\"), bag.has(\"c\"), bag.matches(Bag([\"a\", \"b\"])), Bag([1.5]).has(1.5))
    print(Samples([3, 9, 2]).top(), Samples([0.5]).top())
    print(distinct([\"a\", \"b\", \"a\"]), distinct([1, 1, 2]))
    print(shared([\"a\", \"b\", \"a\"], [\"a\"]), shared([1.5, 2.5], [2.5, 1.5]))
    print(maps(shout, \"a\", \"a!\"), maps(shout, \"a\", \"b\"))
    print(holds([(\"a\", 1)], \"a\", 1), holds([(1, \"x\")], 1, \"y\"))
",
        "\
True False True True
9 0.5
['a', 'b'] [1, 2]
1 2
True False
True False
",
    )
    .unwrap();
}
