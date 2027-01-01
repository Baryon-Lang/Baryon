//! Python's everyday built-in functions, built and run (roadmap 1.7.68 to 1.7.73). Each program
//! prints what CPython prints for the same program, but where a test says it differs.

use super::examples::prints;

/// `str(x)` gives the text `print(x)` writes, for every kind of value (roadmap 1.7.68).
#[test]
fn str_gives_the_text_print_writes() {
    let program = r#"
from pathlib import Path


class Point(Struct):
    x: f64
    y: f64


class Color(Enum):
    RED = 1


def show[T](value: T) -> str:
    return str(value)


def tag(value: i64 | None) -> str:
    return "<" + str(value) + ">"


def names() -> list[str]:
    return ["a", "b"]


def main():
    x = 1.5
    print(str(x) + "!", str(5), str(-0.0), str(1e300), str(1e16), str(0.1 + 0.2))
    print(str(True), str(None), str(2 + 3j), str("text"))
    xs = [1, 2, 3]
    print(str(xs), str(xs[0] * 2), str(names()), str({"a": 1.5}), str((1, "b")))
    print(str(Point(1.0, 2.5)), str(Color.RED), tag(None), tag(3))
    print(len(str(12345)), str(12345)[::-1], "1" in str(10))
    print([str(n) for n in xs], ", ".join([str(n) for n in xs]))
    print(show(2.5), show("q"), show(xs), xs)
    print(str(Array([1.0, 2.0])), str(Path("a/b")), str(f32(0.1)), str(u8(7)))
    text = str(names()[0])
    text += str(len(text))
    print(text)
"#;
    prints(
        "built-ins-str",
        program,
        "1.5! 5 -0.0 1e+300 1e+16 0.30000000000000004\n\
         True None (2+3j) text\n\
         [1, 2, 3] 2 ['a', 'b'] {'a': 1.5} (1, 'b')\n\
         Point(x=1.0, y=2.5) Color.RED <None> <3>\n\
         5 54321 True\n\
         ['1', '2', '3'] 1, 2, 3\n\
         2.5 q [1, 2, 3] [1, 2, 3]\n\
         [1. 2.] a/b 0.1 7\n\
         a1\n",
    )
    .unwrap();
}

/// `repr(x)` is the text `f"{x!r}"` writes, and `len` of a tuple is its number of items, once
/// the tuple has been computed (roadmap 1.7.121.4).
#[test]
fn repr_quotes_text_and_a_tuple_has_a_length() {
    let program = r#"
from pathlib import Path


class Star(Struct):
    name: str
    mass: f64


class Moon(Struct):
    name: str

    def __repr__(self) -> str:
        return f"Moon({self.name!r})"


def pair() -> tuple[i64, str]:
    print("made")
    return (1, "b")


def quoted[T](value: T) -> str:
    return repr(value)


def main():
    name = "it's\n"
    print(repr(name), repr("a"), repr(1.5), repr(None), repr(("x", 1)), repr({"a": "b"}))
    print(repr(name) + "!", len(repr("abc")), quoted("q"), quoted(["n\n"]))
    print([repr(word) for word in ["a", "b"]], repr(repr("a")), repr(name) == f"{name!r}")
    print(repr(Star("Sirius", 2.0)), repr(Path("a/b")), repr(Array([1.0, 2.0])))
    print(repr(Moon("Io")), quoted(Moon("Io")), len(repr(Moon("Io"))))
    print(len(Array([[1, 2]]).shape), len(pair()), len((1, 2, 3)))
    kept = ("a", [1], 2.0)
    count = len(kept)
    print(count, kept)
"#;
    prints(
        "built-ins-repr",
        program,
        "\"it's\\n\" 'a' 1.5 None ('x', 1) {'a': 'b'}\n\
         \"it's\\n\"! 5 'q' ['n\\n']\n\
         [\"'a'\", \"'b'\"] \"'a'\" True\n\
         Star(name='Sirius', mass=2.0) PosixPath('a/b') [1. 2.]\n\
         Moon('Io') Moon('Io') 10\n\
         made\n\
         2 2 3\n\
         3 ('a', [1], 2.0)\n",
    )
    .unwrap();
}

/// `str` of a quantity and of a unit names the unit, as `print` does (decision 0078).
#[test]
fn str_of_a_quantity_has_its_unit() {
    let program = "\
from astrobaryon import units as u


def main():
    speed = 3.0 * u.km / u.s
    print(speed)
    print(str(speed), str(u.km))
";
    prints(
        "built-ins-str-units",
        program,
        "3.0 km / s\n3.0 km / s km\n",
    )
    .unwrap();
}

/// The program of [`generators_give_what_python_gives`].
const GENERATORS: &str = r#"
def loud(x: int) -> bool:
    print("loud", x)
    return x > 2


def words() -> list[str]:
    print("words")
    return ["ab", "c", "def"]


def norm(xs: list[float]) -> float:
    return sum(x * x for x in xs) ** 0.5


def main():
    xs = [1, 2, 3, 4]
    fs = [0.1, 0.2, 0.3, 1e16, 1.0, -1e16]
    print(sum(x * x for x in xs), sum((x for x in xs), 10), sum((x for x in xs), start=0.5))
    print(sum(f for f in fs), sum(fs), sum([f for f in fs]))
    print(sum((f for f in fs), 5), sum(fs, 5), sum((f for f in fs), 5.0), sum(fs, 5.0))
    print(sum((f for f in fs), 9007199254740993), sum(fs, 9007199254740993))
    print(sum(x > 2 for x in xs), sum([True, False, True]), sum((x > 2 for x in xs), 1.5))
    print(any(loud(x) for x in xs))
    print(all(loud(x) for x in xs))
    print(any(x > 9 for x in xs), all(x > 0 for x in xs))
    print(any(w == "c" for w in words()), all(len(w + "!") > 2 for w in words()))
    print(any([False, True]), all([False, True]), any([x > 5 for x in xs]), all([x > 0 for x in xs]))
    empty: list[bool] = []
    print(any(empty), all(empty), sum(empty), sum(f for f in fs if f > 1e17), sum(x for x in xs if x > 9))
    print(sum(i * j for i in range(4) for j in range(i) if j != 1))
    print(any(loud(i * j) for i in range(5) for j in range(i)))
    print(all(not loud(i * j) for i in range(5) if i != 1 for j in range(i)))
    print(sum(a * b for a, b in zip(xs, fs)), norm([3.0, 4.0]))
    print(sum(len(w) for w in words()), sum(c == "a" for c in "banana"))
    print(sum(sum(x * y for y in xs) for x in xs), any(any(y == x + 3 for y in xs) for x in xs))
    print(all(sum(y for y in xs if y < x) < 7 for x in xs), sum((x for x in xs), xs[0] + 1))
    d = {"a": 1, "b": 2}
    print(sum(v for v in d.values()), sum(d[k] for k in d), any(k == "b" for k in d))
    flag = True
    flag = any(flag and x == 7 for x in xs)
    print(flag, 1 + sum(x for x in xs) * 2, "yes" if any(x == 2 for x in xs) else "no")
    if len(xs) > 9 or all(x < 5 for x in xs) and not any(x == 9 for x in xs):
        print("in")
    n = 0
    while any(x > n for x in xs):
        n += 1
    print(n, sum(1 for _ in xs), sum(1 for w in words() if any(c == "c" for c in w)))
    print(sum(1e308 * 10.0 if x == 1 else 1.0 for x in xs), sum(-0.0 for x in xs))

"#;

/// `any`, `all` and generators in `sum`, `any` and `all`: which values are computed, in what
/// order, and the bits of a float sum are CPython's (roadmap 1.7.69 and 1.7.70). Only the empty
/// float sum differs, `0.0` where CPython gives the integer `0`.
#[test]
fn generators_give_what_python_gives() {
    prints(
        "built-ins-generators",
        GENERATORS,
        "30 20 10.5\n\
         1.6 1.6 1.6\n\
         6.6 6.6 6.6 6.6\n\
         9007199254740994.0 9007199254740994.0\n\
         2 2 3.5\n\
         loud 1\n\
         loud 2\n\
         loud 3\n\
         True\n\
         loud 1\n\
         False\n\
         False True\n\
         words\n\
         words\n\
         True False\n\
         True False False True\n\
         False True 0 0.0 0\n\
         6\n\
         loud 0\n\
         loud 0\n\
         loud 2\n\
         loud 0\n\
         loud 3\n\
         True\n\
         loud 0\n\
         loud 2\n\
         loud 0\n\
         loud 3\n\
         False\n\
         4e+16 5.0\n\
         words\n\
         6 3\n\
         100 True\n\
         True 12\n\
         3 3 True\n\
         False 21 yes\n\
         in\n\
         words\n\
         4 4 1\n\
         inf 0.0\n",
    )
    .unwrap();
}

/// Generators whose values own memory, may fail or read arrays, and a generator inside a
/// parallel loop.
#[test]
fn generators_over_text_structs_and_arrays() {
    let program = r#"
def names(n: int) -> list[str]:
    return ["abcdefghijklmnopqrstuvwxyzabcdefghijkl" + str(i) for i in range(n)]


class Star(Struct):
    name: str
    mass: f64


def total(stars: list[Star]) -> f64:
    return sum(s.mass for s in stars if len(s.name) > 2)


def checked(words: list[str]) -> Raises[bool, ValueError]:
    return any(int(w) > 2 for w in words)


def main():
    words = names(5)
    print(any(w + "x" == "abcdefghijklmnopqrstuvwxyzabcdefghijkl3x" for w in words), all(w.upper() == w for w in words))
    print(any(len(v + w) > 77 and v == w for v in names(3) for w in names(3) if len(v + w) > 1))
    print(all([a + "q" for a in names(2)][0] == v + "q" for v in names(3)))
    print(sum(len(w + "ab") for w in names(3)), any(w.startswith("2") for w in names(4)))
    print(total([Star("Vega", 2.1), Star("Al", 9.0), Star("Sirius", 2.06)]))
    try:
        print(checked(["1", "3", "x"]))
        print(checked(["1", "x", "3"]))
    except ValueError as error:
        print(error)
    grid = Array([[True, False], [True, True]])
    print(any(grid[0, :]), all(grid[1, :]), any(Array([1.0, 2.0]) > 1.5), all(Array([1.0, 2.0]) > 1.5))
    print(sum(Array([True, True, False])), sum(x for x in Array([1.5, 2.5])))
    print(any(v is None for v in [1.0, None]), sum(v for v in [1.0, None, 2.5] if v is not None))
    out = Array.zeros(4)
    for i in prange(4):
        out[i] = sum(f64(i * j) for j in range(5))
    print(out, all(o >= 0.0 for o in out))
    print(any(line == "b" for line in "a\nb\nc".splitlines()))
    print(any(k + str(v) == "b2" for k, v in {"a": 1, "b": 2}.items()))
    small = [u8(200), u8(50)]
    print(sum(x for x in small), sum(i64(x) for x in small))
"#;
    prints(
        "built-ins-generators-owned",
        program,
        "True False\n\
         True\n\
         False\n\
         123 False\n\
         4.16\n\
         True\n\
         invalid literal for int() with base 10: 'x'\n\
         True True True False\n\
         2 4.0\n\
         True 3.5\n\
         [ 0. 10. 20. 30.] True\n\
         True\n\
         True\n\
         250 250\n",
    )
    .unwrap();
}

/// `list`, `sorted`, `min`, `max`, `fsum` and `join` take a generator, whose values they list first
/// (roadmap 1.7.121.1, 1.14.73). A generator inside a generator, and one inside a `sum`'s, keep their
/// own loops.
#[test]
fn generators_given_to_calls_that_list_their_values() {
    let program = r#"import math
from math import fsum


def main():
    ns = [3, 1, 2]
    words = ["bb", "a", "ccc"]
    print(", ".join(str(n) for n in ns), "".join(c for c in "abc" if c != "b"))
    print(sorted(n * 2 for n in ns), sorted((n * 2 for n in ns), reverse=True))
    print(list(n for n in ns if n > 1), list(list(x + 1 for x in row) for row in [[1, 2], [3]]))
    print(max(n * n for n in ns), min(abs(n - 2) for n in ns), max((len(w) for w in words)))
    print(sorted(w.upper() for w in words), sum(max(x for x in row) for row in [[1, 2], [3, 4]]))
    print("-".join(sorted(str(n) for n in ns)), any(max(m + n for m in ns) > 5 for n in ns))
    print(math.fsum(0.1 for i in range(10)), fsum(1.0 / n for n in ns if n > 1))
    try:
        print(max(int(w) for w in ["1", "x"]))
    except ValueError:
        print("not a number")
"#;
    prints(
        "built-ins-listed-generators",
        program,
        "3, 1, 2 ac\n\
         [2, 4, 6] [6, 4, 2]\n\
         [3, 2] [[2, 3], [4]]\n\
         9 0 3\n\
         ['A', 'BB', 'CCC'] 6\n\
         1-2-3 True\n\
         1.0 0.8333333333333333\n\
         not a number\n",
    )
    .unwrap();
}

/// `dict` and `Counter` take a generator, whose values they list first
/// (roadmap 1.7.133).
#[test]
fn dicts_and_counters_take_a_generator() {
    let program = r#"
from collections import Counter


def main():
    words = ["pear", "fig", "apple", "fig"]
    print(dict((word.upper(), len(word)) for word in words))
    print(Counter(len(word) for word in words).most_common(1))
    print(len(set(word[0] for word in words)))
"#;
    prints(
        "built-ins-dict-counter-generators",
        program,
        "{'PEAR': 4, 'FIG': 3, 'APPLE': 5}\n\
         [(3, 2)]\n\
         3\n",
    )
    .unwrap();
}
