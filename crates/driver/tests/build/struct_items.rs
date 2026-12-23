//! Structs inside a list or a tuple, compared by the `__eq__` their class defines (issue #2525):
//! `in`, `count`, `index`, `remove`, `==` and `!=`. Each call of `__eq__` prints the numbers of its
//! two structs, so the expected text, which is what Python prints for the same program, holds
//! the order of the calls and where each search stops.

use super::examples::prints;

/// Structs that move, a `Copy` struct and a generic one, in lists, tuples and lists of either,
/// with other calls beside the comparisons.
const COMPARED: &str = r#"class Q(Struct):
    s: str
    k: int

    def __eq__(self, other: Q) -> bool:
        print("eq", self.k, other.k, end="; ")
        return self.s == other.s


class C(Struct, Copy):
    n: int

    def __eq__(self, other: C) -> bool:
        return self.n % 3 == other.n % 3


class Two[T: Copy](Struct):
    a: T
    b: str

    def __eq__(self, other: Two[T]) -> bool:
        return self.b == other.b


def among[T: Copy](x: T, tag: str) -> bool:
    items = [Two(x, "a"), Two(x, "b")]
    return Two(x, tag.copy()) in items


def main():
    qs = [Q("a", 0), Q("b", 1), Q("b" + "", 2)]
    print(Q("b", 9) in qs, qs.count(Q("b", 8)), qs.index(Q("b", 7)), Q("z", 6) not in qs)
    qs.remove(Q("b", 5))
    print([q.k for q in qs])
    same = [Q("a", 10), Q("b", 11)]
    print(qs == same, qs != same, (1, Q("c", 3)) == (1, Q("c", 4)))
    print(C(4) in [C(2), C(1)], [C(1)] == [C(4)], C(5) in (C(1), C(2)))
    pairs = [("x", Q("p", 30)), ("y", Q("p", 31))]
    print(("y", Q("p", 32)) in pairs, pairs.index(("y", Q("p", 33))))
    nested = [[Q("n", 40)], [Q("o", 41)]]
    print([Q("o", 42)] in nested, nested.count([Q("n", 43)]))
    print(among(1.5, "b"), among(2, "c"))
    print(1 in [None, 1], [None, "a"].count("a"))
    a = [Q("s", 60)]
    b = [Q("s", 61)]
    print(a == b, qs.pop().k)
    print(a == b == a, a[0] in b and b[0] in a)
    if a[0] in b:
        print("in")
    while qs != []:
        qs.pop()
    print(len(qs))
"#;

#[test]
fn structs_in_lists_and_tuples_compare_by_their_eq() {
    prints(
        "struct-items",
        COMPARED,
        "\
eq 0 9; eq 1 9; eq 0 8; eq 1 8; eq 2 8; eq 0 7; eq 1 7; eq 0 6; eq 1 6; eq 2 6; True 2 1 True
eq 0 5; eq 1 5; [0, 2]
eq 0 10; eq 2 11; eq 0 10; eq 2 11; eq 3 4; True False True
True True True
eq 31 32; eq 31 33; True 1
eq 40 42; eq 41 42; eq 40 43; eq 41 43; True 1
True False
True 1
eq 60 61; True 2
eq 60 61; eq 61 60; eq 61 60; eq 60 61; True True
eq 61 60; in
0
",
    )
    .unwrap();
}

/// A struct that may be missing. Python would call `__eq__` with the `None` too, which this one
/// could not read; here a missing value equals only another.
const MISSING: &str = "\
class Star(Struct):
    name: str

    def __eq__(self, other: Star) -> bool:
        return self.name == other.name


def main():
    stars: list[Star | None] = [None, Star(\"Vega\"), None]
    print(Star(\"Vega\") in stars, Star(\"Rigel\") in stars, None in stars)
    print(stars.count(None), stars.index(Star(\"Vega\")))
    print(1 in [None, 1], [None, \"a\"].count(\"a\"))
";

#[test]
fn a_missing_struct_equals_none_alone() {
    prints(
        "struct-items-missing",
        MISSING,
        "True False True\n2 1\nTrue 1\n",
    )
    .unwrap();
}
