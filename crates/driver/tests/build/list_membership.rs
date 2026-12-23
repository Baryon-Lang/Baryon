//! `in`, `count` and `==` on lists of paths and of values that may be `None` (roadmap 1.9.1442).

use super::examples::prints;

/// The program, run by `Python` 3 too with plain classes for the structs.
const PROGRAM: &str = "\
from pathlib import Path


class Cat(Struct):
    n: int


class Dog(Struct):
    n: int


def missing(pets: list[Cat | Dog | None]) -> bool:
    return None in pets


def main():
    p = [Path(\"a\"), Path(\"b\")]
    print(p == p, p.count(Path(\"a\")), Path(\"b\") in p, Path(\"c\") in p, Path(\"c\") not in p)
    n = [1, None, 2]
    print(n == n, None in n, n.count(1), n.count(None), 2 in n, 3 in n, 2.0 in n, None not in n)
    s = [\"a\", None]
    print(\"a\" in s, \"b\" in s, None in s, s.count(\"a\"), s == [\"a\", None], s != [\"a\"])
    q = [1.5, 2.5]
    print(None in q)
    w = [[\"a\"], [\"b\"]]
    print(w == w, [\"a\"] in w, w.count([\"b\"]))
    t = [(1, \"a\"), (2, \"b\")]
    print(t == t, (1, \"a\") in t)
    print(missing([Cat(1), Dog(2)]), missing([Cat(1), None]))
";

/// Each line is what `Python` 3 prints. `None` is found in a list of a union as well, where the
/// answer was once always `False` (issue #2260).
#[test]
fn lists_of_paths_and_optionals_are_searched_as_python_searches_them() {
    prints(
        "list-membership-optional",
        PROGRAM,
        "\
True 1 True False True
True True 1 1 True False True False
True False True 1 True True
False
True True 1
True True
False True
",
    )
    .unwrap();
}
