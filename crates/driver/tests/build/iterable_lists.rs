//! `sorted` and `sort` of tuples (roadmap 1.7.65), and `list` and `sorted` of whatever a `for` loop
//! goes over (1.7.66). Each program prints what `CPython` prints for it, read as Python, but for
//! two things: a new list's elements are copies, where Python's list shares them, and an element
//! of an array prints as a number, not as `np.float64(1.0)`.

use super::examples::prints;

/// Tuples sorted with and without a key, and lists of structs and lists sorted into new ones.
const TUPLES: &str = r#"
class Star(Struct):
    name: str
    mass: f64


def mass(s: Star) -> f64:
    return s.mass


def risky(s: Star) -> Raises[f64, ValueError]:
    if s.mass > 5.0:
        raise ValueError("heavy")
    return -s.mass


def second(p: tuple[str, i64]) -> i64:
    return p[1]


def main() -> None:
    stars = [Star(f"b{1}", 3.0), Star(f"a{2}", 1.0)]
    light = sorted(stars, key=mass)
    print([s.name.copy() for s in light], stars[0].name)
    try:
        print([s.name.copy() for s in sorted(stars, key=risky)])
        stars.append(Star("z", 9.0))
        stars = sorted(stars, key=risky)
    except ValueError as e:
        print("heavy", len(stars))
    stars = sorted(stars, key=mass, reverse=True)
    print(stars[0].name)
    d = {f"k{2}": 5, f"k{1}": 7, "a": 1}
    print(sorted(d.items(), key=second))
    print(sorted(d, key=len))
    rows = [[f"x{1}"], ["y", "z"]]
    copy = list(rows)
    copy[0][0] = "changed"
    print(rows, copy, sorted(rows, key=len, reverse=True))
    ps = [(True, f"b{1}", 2.5), (False, "z", 1.0), (True, "a", 0.0), (False, "z", -1.0)]
    print(sorted(ps))
    print(sorted(ps, reverse=True))
    ps.sort()
    print(ps)
    nested = [((1, "b"), 2), ((1, "a"), 3), ((0, "z"), 9)]
    nested.sort(reverse=True)
    print(nested)
    empty: list[tuple[i64, str]] = []
    print(sorted(empty))
    e: dict[str, i64] = {}
    print(sorted(e), list(e))
"#;

#[test]
fn tuples_and_structs_are_sorted_into_new_lists() {
    prints(
        "sort-tuples",
        TUPLES,
        "\
['a2', 'b1'] b1
['b1', 'a2']
heavy 3
z
[('a', 1), ('k2', 5), ('k1', 7)]
['a', 'k2', 'k1']
[['x1'], ['y', 'z']] [['changed'], ['y', 'z']] [['y', 'z'], ['x1']]
[(False, 'z', -1.0), (False, 'z', 1.0), (True, 'a', 0.0), (True, 'b1', 2.5)]
[(True, 'b1', 2.5), (True, 'a', 0.0), (False, 'z', 1.0), (False, 'z', -1.0)]
[(False, 'z', -1.0), (False, 'z', 1.0), (True, 'a', 0.0), (True, 'b1', 2.5)]
[((1, 'b'), 2), ((1, 'a'), 3), ((0, 'z'), 9)]
[]
[] []
",
    )
    .unwrap();
}

/// `sorted` of every kind of value a loop goes over.
const SORTED: &str = r#"
def main() -> None:
    print(sorted([3, 1, 2], reverse=True))
    print(sorted(["b", "a"], reverse=True))
    d = {"b": 1, "a": 2}
    print(sorted(d))
    print(sorted(d.keys()))
    print(sorted(d.values()))
    print(sorted(d.items()))
    print(sorted((3, 1, 2)))
    print(sorted("hello"))
    print(sorted([True, False]))
    a: list[f32] = [2.0, 1.0]
    print(sorted(a))
    print(sorted(range(5), reverse=True))
    ps = [(2, "b"), (1, "z"), (2, "a")]
    print(sorted(ps))
    ps.sort()
    ps.sort(reverse=True)
    bs = [True, False]
    bs.sort()
    ls = [[2, 1], [1, 5]]
    print(sorted({"b": 1, "a": 2}, key=len))
    print(sorted(d, reverse=True))
    print(sorted(Array([3.0, 1.0])))
"#;

#[test]
fn whatever_a_loop_goes_over_is_sorted() {
    prints(
        "sort-iterables",
        SORTED,
        "\
[3, 2, 1]
['b', 'a']
['a', 'b']
['a', 'b']
[1, 2]
[('a', 2), ('b', 1)]
[1, 2, 3]
['e', 'h', 'l', 'l', 'o']
[False, True]
[1.0, 2.0]
[4, 3, 2, 1, 0]
[(1, 'z'), (2, 'a'), (2, 'b')]
['b', 'a']
['b', 'a']
[1.0, 3.0]
",
    )
    .unwrap();
}

/// `list` of every kind of value a loop goes over.
const LISTED: &str = r#"
def main() -> None:
    d = {"b": 1, "a": 2}
    print(list(d))
    print(list(d.keys()))
    print(list(d.values()))
    print(list(d.items()))
    print(list((3, 1, 2)))
    print(list("hello"))
    print(list(range(5)))
    print(list([3, 4]))
    print(list(Array([3.0, 1.0])))
    print(list(enumerate(["a"])))
    print(list([[1], [2]]))
    print(list(zip([1, 2], ["x", "y"])))
    print(list(reversed(["p", "q"])))
    print(sorted(zip([2, 1], ["x", "y"])), sorted(enumerate("ba"), reverse=True))
    print(list([f"a{1}"]), list((f"t{1}", "u")), list(range(10, 0, -3)))
"#;

#[test]
fn whatever_a_loop_goes_over_makes_a_list() {
    prints(
        "list-iterables",
        LISTED,
        "\
['b', 'a']
['b', 'a']
[1, 2]
[('b', 1), ('a', 2)]
[3, 1, 2]
['h', 'e', 'l', 'l', 'o']
[0, 1, 2, 3, 4]
[3, 4]
[3.0, 1.0]
[(0, 'a')]
[[1], [2]]
[(1, 'x'), (2, 'y')]
['q', 'p']
[(1, 'y'), (2, 'x')] [(1, 'a'), (0, 'b')]
['a1'] ['t1', 'u'] [10, 7, 4, 1]
",
    )
    .unwrap();
}

/// New lists own their elements, and the arguments are computed once, left to right.
const COPIES: &str = r#"
def flag(s: str) -> bool:
    print("flag", s)
    return s == "a"


def table() -> dict[str, i64]:
    print("table")
    return {f"q{1}": 2, "a": 3}


def firsts[T: Copy](xs: list[T]) -> list[T]:
    return list(xs)


def main() -> None:
    print(sorted(table().items(), reverse=flag("a")))
    print(firsts([3, 4]), sorted(table()))
    xs = [f"a{2}", f"a{1}"]
    xs = sorted(xs)
    ys = list(xs)
    ys[0] = "new"
    print(xs, ys)
    xs = list(xs)
    ts = [(2, f"b{1}"), (1, "c")]
    ts = sorted(ts)
    print(ts, xs)
    for k in sorted(table()):
        print(k)
    for name, n in sorted({"b": 1, "a": 2}.items()):
        print(name, n)
    print(len(list("héllo")), sum(sorted([2, 1])), "-".join(sorted("cab")))
    m: list[tuple[str, f64 | None]] = [("a", None), ("b", 1.0)]
    print(list(m), list(dict_of().values()))
    c = [t for t in list(range(3))]
    print(c, list(range(2, 2)), list(""))


def dict_of() -> dict[i64, list[str]]:
    return {1: [f"v{1}"], 2: []}
"#;

#[test]
fn a_new_list_owns_its_elements() {
    prints(
        "list-copies",
        COPIES,
        "\
table
flag a
[('q1', 2), ('a', 3)]
table
[3, 4] ['a', 'q1']
['a1', 'a2'] ['new', 'a2']
[(1, 'c'), (2, 'b1')] ['a1', 'a2']
table
a
q1
a 2
b 1
5 3 a-b-c
[('a', None), ('b', 1.0)] [['v1'], []]
[0, 1, 2] [] []
",
    )
    .unwrap();
}
