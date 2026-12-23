//! `min` and `max` of a list of `str`s, `bool`s and tuples, and with `key=` and `default=` (roadmap
//! 1.7.57), built and run under Valgrind. The values are CPython's, but for a NaN number or
//! key, which is the result wherever it stands, as `numpy.min` gives it.

use super::wider_counters::prints_cleanly;
use std::io;

/// Every kind of element and key, a key that raises, empty lists with a default of each type and
/// of `None`, and results that outlive a change of the list.
const PROGRAM: &str = r#"from math import nan


class Star(Struct, Copy):
    x: f64
    mag: f64


def mag(s: Star) -> f64:
    return s.mag


def second(p: tuple[int, int]) -> int:
    return p[1]


def by_two(p: tuple[int, int]) -> tuple[int, int]:
    return (p[0] % 2, p[1])


def number(text: str) -> Raises[int, ValueError]:
    return int(text)


def tail(text: str) -> Raises[str, ValueError]:
    if len(text) < 2:
        raise ValueError("too short")
    return text[1:]


def show(xs: list[f64]):
    top = max(xs, default=None)
    if top is None:
        print("nothing")
    else:
        print("top", top)


def main():
    words = ["pear", "fig", "banana", "kiwi", "Zoo"]
    print(min(words), max(words), min(words, key=len), max(words, key=len), min(words, key=str.lower))
    stars = [Star(1.0, 5.0), Star(2.0, 3.0), Star(3.0, 3.0)]
    print(min(stars, key=mag).x, max(stars, key=mag).x)
    pairs = [(3, 2), (1, 7), (2, 1), (1, 1)]
    print(min(pairs), max(pairs), min(pairs, key=second), max(pairs, key=by_two))
    print(max([-5, 3, 4], key=abs), min([True, False]), max([2.5, nan, 1.0], key=abs))
    empty: list[f64] = []
    none: list[str] = []
    print(min(empty, default=0.0), max(empty, default=1), min(none, default="none"), max(words, default="none"))
    show(empty)
    show([1.5, 2.5])
    no_stars: list[Star] = []
    print(min(no_stars, key=mag, default=Star(0.0, 0.0)).x)
    first = min(no_stars, key=mag, default=None)
    print(first is None)
    try:
        print(max(["12", "9", "100"], key=number))
        print(max(["12", "x", "100"], key=number))
    except ValueError as e:
        print(e)
    try:
        print(min(["bz", "ca", "ab"], key=tail))
        print(max(["bz", "ca", "x"], key=tail))
    except ValueError as e:
        print(e)
    print(min([nan, 1.0], key=abs), min([1.0, nan, 0.5], key=abs))
    a = Array([3.0, 1.0])
    print(min(a, default=9.0), max(Array.zeros(0), default=9.0))
    word = max(words, key=len)
    words.append(word + "s")
    print(word, words)
    best = min(words, default=None)
    if best is not None:
        print(best)
    name = "abc"
    print(max(none, default=name), name)
    print(min([(2.0, 1), (nan, 0), (1.0, 5)]))
"#;

/// The elements are those Python gives.
#[test]
fn the_smallest_and_largest_elements_are_pythons() -> io::Result<()> {
    prints_cleanly(
        "extremes",
        PROGRAM,
        r#"Zoo pear fig banana banana
2.0 1.0
(1, 1) (3, 2) (2, 1) (1, 7)
-5 False nan
0.0 1.0 none pear
nothing
top 2.5
0.0
True
100
ValueError(message="invalid literal for int() with base 10: 'x'")
ca
ValueError(message='too short')
nan nan
1.0 9.0
banana ['pear', 'fig', 'banana', 'kiwi', 'Zoo', 'bananas']
Zoo
abc abc
(1.0, 5)
"#,
    )
}

/// The reference page's example prints what it says.
#[test]
fn the_reference_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/collection-types.md");
    let example = page
        .split("```python\n")
        .find(|block| block.starts_with("class Reading("))
        .and_then(|block| block.split("```").next())
        .unwrap_or_default();
    let expected = "Altair Sirius\n(3, 0.1)\n1.0\nno reading\n0.0\n";
    prints_cleanly("extremes-page", example, expected)
}
