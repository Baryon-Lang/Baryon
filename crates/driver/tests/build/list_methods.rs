//! The methods of a list but `append` and `copy` (roadmap 1.7.48 and 1.7.54), and arrays made from
//! a shape held in a tuple (1.7.48). Every expected text is what Python, or `NumPy`, prints for the
//! same program, except where a NaN is sorted, which goes last (language reference, "Lists").

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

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

/// `insert` at every position and past both ends, `pop` with an index, `extend` and `clear`, on
/// numbers, text, structs, lists and optionals, through a field, a dict and an `InOut` parameter,
/// with an index and a value that call functions or read the list itself.
const EDITS: &str = "\
class Cat(Struct):
    name: str


class Holder(Struct):
    xs: list[int]

    def push(self: InOut[Self], x: int) -> None:
        self.xs.insert(0, x)


def front(xs: InOut[list[str]], word: str) -> None:
    xs.insert(0, word.copy())


def at(i: int) -> int:
    print(\"at\", i)
    return i


def main():
    for i in range(-5, 6):
        xs = [10, 20, 30]
        xs.insert(i, 7)
        print(i, xs)
    xs = [1, 2, 3]
    xs.insert(-1, 9)
    xs.insert(100, 8)
    xs.insert(-100, 0)
    print(xs)
    print(xs.pop(0), xs.pop(-1), xs.pop(1))
    print(xs)
    xs.extend([4, 5])
    xs.extend(xs)
    print(xs)
    xs.insert(at(1), at(2))
    print(xs)
    xs.clear()
    print(xs, len(xs))
    xs.append(3)
    words = [f\"b{1}\", \"c\"]
    front(words, f\"a{0}\")
    words.insert(2, words[0].copy())
    words.extend(words)
    more = [f\"z{9}\"]
    words.extend(more)
    print(words)
    print(more, words.pop(1))
    print(words)
    h = Holder([5, 4])
    h.push(6)
    h.xs.extend(xs)
    print(h.xs)
    cats = [Cat(f\"x{k}\") for k in range(3)]
    cats.insert(1, Cat(\"new\"))
    gone = cats.pop(2)
    cats.pop(0)
    for cat in cats:
        print(cat.name)
    print(gone.name)
    cats.clear()
    print(len(cats))
    table = {\"k\": [[2, 1], [3]]}
    table[\"k\"][0].insert(1, 5)
    table[\"k\"].insert(0, [7])
    print(table)
    print(table[\"k\"].pop(1))
    table[\"k\"].clear()
    print(table)
    maybe = [1.5, None]
    maybe.insert(0, None)
    maybe.insert(1, 2)
    narrow: list[f32] = [0.1]
    narrow.insert(0, 0.2)
    narrow.extend([0.3])
    print(maybe, narrow)
    u: u8 = 1
    ys = [1, 2, 3]
    ys.insert(u, 4)
    print(ys)
    print(ys.pop(u))
    lent = [1, 2, 3]
    lent.insert(len(lent), lent[0])
    lent.insert(lent.pop(), lent.pop())
    print(lent)
";

/// What Python prints for the same program, but for `2.0`, which a `list[f64 | None]` holds where
/// Python keeps the `2`.
#[test]
fn lists_grow_and_shrink_anywhere() {
    prints(
        "list-edits",
        EDITS,
        "\
-5 [7, 10, 20, 30]
-4 [7, 10, 20, 30]
-3 [7, 10, 20, 30]
-2 [10, 7, 20, 30]
-1 [10, 20, 7, 30]
0 [7, 10, 20, 30]
1 [10, 7, 20, 30]
2 [10, 20, 7, 30]
3 [10, 20, 30, 7]
4 [10, 20, 30, 7]
5 [10, 20, 30, 7]
[0, 1, 2, 9, 3, 8]
0 8 2
[1, 9, 3]
[1, 9, 3, 4, 5, 1, 9, 3, 4, 5]
at 1
at 2
[1, 2, 9, 3, 4, 5, 1, 9, 3, 4, 5]
[] 0
['a0', 'b1', 'a0', 'c', 'a0', 'b1', 'a0', 'c', 'z9']
['z9'] b1
['a0', 'a0', 'c', 'a0', 'b1', 'a0', 'c', 'z9']
[6, 5, 4, 3]
new
x2
x1
0
{'k': [[7], [2, 5, 1], [3]]}
[2, 5, 1]
{'k': []}
[None, 2.0, 1.5, None] [0.2, 0.1, 0.3]
[1, 4, 2, 3]
4
[1, 3, 2]
",
    )
    .unwrap();
}

/// Every way of making room in lists of up to six elements, then taking it away again, against
/// the same steps written with slices.
const EVERY_POSITION: &str = "\
def main():
    wrong = 0
    for n in range(7):
        for i in range(-9, 10):
            xs = [f\"w{k}\" for k in range(n)]
            at = min(max(i + n if i < 0 else i, 0), n)
            expected = xs[:at]
            expected.append(\"new\")
            expected.extend(xs[at:])
            xs.insert(i, \"new\")
            wrong += 0 if xs == expected else 1
            taken = xs.pop(at)
            expected[at : at + 1] = []
            wrong += 0 if taken == \"new\" and xs == expected else 1
    print(wrong)
";

#[test]
fn every_position_takes_an_element_and_gives_it_back() {
    prints("list-positions", EVERY_POSITION, "0\n").unwrap();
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

/// `pop` checks its index as `xs[i]` does, one computed when the program runs included.
#[test]
fn a_pop_out_of_range_panics() {
    for (number, (index, shown)) in [("3", 3), ("-4", -1), ("len(xs) - 4", -1)]
        .into_iter()
        .enumerate()
    {
        let text = format!("def main():\n    xs = [1, 2, 3]\n    print(xs.pop({index}))\n");
        let directory =
            package(&format!("list-pop-range-{number}"), &[("main.byn", &text)]).unwrap();
        let (output, program) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&program).output().unwrap();
        assert_eq!(ran.status.code(), Some(101), "{ran:?}");
        assert_eq!(
            panic_report(&ran),
            format!(
                "panic: index {shown} is out of range for dimension 0 of length 3\n  \
                 --> main.byn:3:18\n"
            )
        );
    }
}

/// `remove` and `index` of numbers, text, tuples, enums, lists and values that may be `None`, the
/// value written, built, or an element of the list itself.
const FOUND: &str = "\
class Phase(Enum):
    GAS = 1
    ICE = 2


def at(i: int) -> int:
    print(\"at\", i)
    return i


def drop_first(names: InOut[list[str]], name: str):
    names.remove(name)


def main():
    xs = [3, 1, 2, 1]
    xs.remove(1)
    print(xs, xs.index(1), xs.index(3))
    xs.remove(xs[0])
    print(xs)
    names = [f\"n{k % 3}\" for k in range(7)]
    names.remove(\"n1\")
    drop_first(names, f\"n{2}\")
    names.remove(names[2])
    print(names, names.index(\"n2\"), names.index(\"n0\", 1), names.index(\"n0\", -3, 100))
    print([1.5, 2.0].index(2), [1, 2, 3].index(3.0), [True, False].index(False))
    t = [(1, \"a\"), (2, \"b\")]
    print(t.index((2, \"b\")))
    t.remove((1, \"a\"))
    print(t)
    maybe = [1.0, None, 3.0]
    maybe.remove(None)
    print(maybe, maybe.index(3.0))
    phases = [Phase.GAS, Phase.ICE]
    print(phases.index(Phase.ICE))
    phases.remove(Phase.GAS)
    print(len(phases))
    rows = [[1], [2, 3]]
    rows.remove([1])
    print(rows, rows.index([2, 3]))
    print(names.index(\"n0\", at(0), at(2)))
    d = {\"k\": [\"a\", \"b\"]}
    d[\"k\"].remove(\"a\")
    print(d)
    u: list[u8] = [250, 5]
    print(u.index(5))
";

/// What Python prints for the same program.
#[test]
fn a_value_is_found_and_taken_out() {
    prints(
        "list-found",
        FOUND,
        "\
[3, 2, 1] 2 0
[2, 1]
['n0', 'n0', 'n2', 'n0'] 2 1 1
1 2 1
1
[(2, 'b')]
[1.0, 3.0] 1
1
1
[[2, 3]] 0
at 0
at 2
0
{'k': ['b']}
1
",
    )
    .unwrap();
}

/// A value that is not in the list stops the program, which names it as Python's `repr` does.
#[test]
fn a_value_that_is_not_there_panics() {
    for (number, (list, call, shown)) in [
        ("[1, 2]", "xs.remove(7)", "7"),
        ("[1, 2]", "xs.index(1, 1)", "1"),
        ("[\"mass\"]", "xs.remove(f\"flu{\"x\"}\")", "'flux'"),
        ("[(1, \"a\")]", "xs.index((2, \"b\"))", "(2, 'b')"),
        ("[[1.5], []]", "xs.remove([2.5])", "[2.5]"),
        ("[\"a\", None]", "xs.remove(wanted)", "'zz'"),
        ("[\"a\"]", "xs.index(unset)", "None"),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!(
            "def main():\n    wanted, unset = maybe(\"zz\"), maybe(\"\")\n    xs = {list}\n    {call}\n    \
             print(wanted, unset)\n\n\ndef maybe(text: str) -> str | None:\n    \
             return text.copy() if len(text) > 0 else None\n"
        );
        let directory = package(&format!("list-missing-{number}"), &[("main.byn", &text)]).unwrap();
        let (output, program) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&program).output().unwrap();
        assert_eq!(ran.status.code(), Some(101), "{ran:?}");
        assert_eq!(
            panic_report(&ran),
            format!("panic: {shown} is not in the list\n  --> main.byn:4:5\n")
        );
    }
}
