//! `sorted(xs, key=f)` and `xs.sort(key=f)` built and run (roadmap 1.7.56). Each line of the
//! programs prints what `CPython` prints for the same program, read as Python. The ownership
//! sweep sorts elements of every kind under Valgrind.

use super::examples::prints;
use super::wider_counters::prints_cleanly;
use std::io;

/// Keys that are a number, a `bool`, a `str` and a tuple, and the built-ins that can be a key.
const KEYS: &str = r#"
def last(word: str) -> str:
    return word[-1].copy()


def even(n: int) -> bool:
    return n % 2 == 0


def narrow(n: int) -> f32:
    return f32(-n)


def nested(n: int) -> tuple[bool, tuple[int, str]]:
    return (n % 2 == 0, (n % 3, f"{n}"))


def scaled(n: int, by: int = -1) -> int:
    return n * by


def by(words: list[str], key: Callable[[str], str]) -> list[str]:
    return sorted(words, key=key)


def main():
    words = ["pear", "Fig", "apple", "kiwi", "Date"]
    print(sorted(words, key=len), sorted(words, reverse=True, key=len))
    print(sorted(words, key=str.lower), sorted(words, key=str.upper, reverse=True))
    print(by(words, last), sorted(words[1:] + ["x"], key=last))
    counts = [5, 1, 4, 2, 8, 7]
    print(sorted(counts, key=even), sorted(counts, key=even, reverse=True))
    print(sorted(counts, key=narrow), sorted(counts, key=nested), sorted(counts, key=scaled))
    print(sorted([3, -1, 2, -5, 1], key=abs), sorted([1.5, -0.5], key=abs))
    print(sorted([3 + 4j, 1 + 0j, -2j], key=abs))
    print(words, counts)
    empty: list[str] = []
    empty.sort(key=len)
    print(empty, sorted(empty, key=len))
"#;

#[test]
fn a_list_is_sorted_by_what_a_function_gives() {
    prints(
        "sort-keys",
        KEYS,
        "\
['Fig', 'pear', 'kiwi', 'Date', 'apple'] ['apple', 'pear', 'kiwi', 'Date', 'Fig']
['apple', 'Date', 'Fig', 'kiwi', 'pear'] ['pear', 'kiwi', 'Fig', 'Date', 'apple']
['apple', 'Date', 'Fig', 'kiwi', 'pear'] ['apple', 'Date', 'Fig', 'kiwi', 'x']
[5, 1, 7, 4, 2, 8] [4, 2, 8, 5, 1, 7]
[8, 7, 5, 4, 2, 1] [1, 7, 5, 4, 2, 8] [8, 7, 5, 4, 2, 1]
[-1, 1, 2, 3, -5] [-0.5, 1.5]
[(1+0j), (-0-2j), (3+4j)]
['pear', 'Fig', 'apple', 'kiwi', 'Date'] [5, 1, 4, 2, 8, 7]
[] []
",
    )
    .unwrap();
}

/// Structs that own text sorted where they are, a NaN last either way, and a key function that
/// fails, whose error passes on and which leaves the list as it was.
const STRUCTS: &str = r#"
from math import nan


class Star(Struct):
    name: str
    magnitude: float


class Unnamed(Exception):
    at: float


def magnitude(star: Star) -> float:
    return star.magnitude


def name(star: Star) -> Raises[str, Unnamed]:
    if star.name == "":
        raise Unnamed(star.magnitude)
    return star.name.copy()


def named(stars: InOut[list[Star]]) -> Raises[None, Unnamed]:
    stars.sort(key=name)


def main():
    stars = [Star("Vega", 0.03), Star("Nova", nan), Star("Sirius", -1.46), Star("Altair", 0.76)]
    stars.sort(key=magnitude)
    print([star.name.copy() for star in stars])
    stars.sort(key=magnitude, reverse=True)
    print([star.name.copy() for star in stars])
    try:
        named(stars)
        print([star.name.copy() for star in stars])
        stars.append(Star("", 9.5))
        named(stars)
    except Unnamed as error:
        print(error.at, [star.name.copy() for star in stars])
"#;

#[test]
fn structs_are_sorted_in_place_by_a_key_that_may_fail() {
    prints(
        "sort-keys-structs",
        STRUCTS,
        "\
['Sirius', 'Vega', 'Altair', 'Nova']
['Altair', 'Vega', 'Sirius', 'Nova']
['Altair', 'Nova', 'Sirius', 'Vega']
9.5 ['Altair', 'Nova', 'Sirius', 'Vega', '']
",
    )
    .unwrap();
}

/// Lists long enough for every way the library sorts, merges and buckets, checked against the
/// two rules of a stable sort: the keys rise, and equal keys keep their order.
const LONG: &str = r#"
def few(n: int) -> int:
    return n * 7919 % 101


def wide(n: int) -> int:
    return n * 7919 % 101 * 1000000007


def real(n: int) -> float:
    return (n * 7919 % 4999) / 7.0


def text(n: int) -> str:
    return f"{n * 7919 % 211}"


def rises[K](values: list[int], keys: list[K], after: Callable[[K, K], bool]) -> bool:
    for at in range(1, len(values)):
        if after(keys[at - 1], keys[at]):
            return False
        if not after(keys[at], keys[at - 1]) and values[at - 1] > values[at]:
            return False
    return True


def more(a: int, b: int) -> bool:
    return a > b


def more_real(a: float, b: float) -> bool:
    return a > b


def more_text(a: str, b: str) -> bool:
    return a > b


def main():
    for count in [2, 9, 33, 1000, 9000]:
        numbers = [n for n in range(count)]
        one = sorted(numbers, key=few)
        two = sorted(numbers, key=wide)
        three = sorted(numbers, key=real)
        four = sorted(numbers, key=text)
        print(
            rises(one, [few(n) for n in one], more),
            one == two,
            rises(three, [real(n) for n in three], more_real),
            rises(four, [text(n) for n in four], more_text),
            sum(one) == sum(numbers) and sum(four) == sum(numbers),
        )
"#;

#[test]
fn long_lists_are_sorted_stably() {
    prints(
        "sort-keys-long",
        LONG,
        &"True True True True True\n".repeat(5),
    )
    .unwrap();
}

/// Sorts of more texts than are sorted by comparing them, each checked item by item: the order of
/// Python's `<` on texts, and equal texts in the order they came in, both ways round.
const MANY_TEXTS: &str = r#"
def text(kind: int, i: int) -> str:
    number = (i * 7919) % 5003
    if kind == 0:
        return f"name{number}"
    if kind == 1:
        return f"/usr/share/{number % 3}/a long way down/{number % 700}"
    if kind == 2:
        return "é\0ü星"[: number % 5] + "\0" * (number % 11)
    if kind == 3:
        return "the same for all"
    if kind == 4:
        return "ab" * (number % 40)
    return "a" * (number % 3000)


def wrong(items: list[tuple[str, int]], falling: bool) -> int:
    """How many neighbours in `items` stand the wrong way round."""
    count = 0
    for at in range(1, len(items)):
        if items[at - 1][0] == items[at][0]:
            count += 1 if items[at - 1][1] > items[at][1] else 0
        elif (items[at - 1][0] < items[at][0]) == falling:
            count += 1
    return count


def main():
    for kind in range(6):
        items = [(text(kind, i), i) for i in range(15000)]
        whole = sorted(items)
        rising = sorted(items, key=lambda pair: pair[0].copy())
        falling = sorted(items, key=lambda pair: pair[0].copy(), reverse=True)
        print(whole == rising, len(falling), wrong(rising, False), wrong(falling, True))
"#;

/// Many texts are in the order of Python's, however much of them is alike.
#[test]
fn many_texts_keep_pythons_order() -> io::Result<()> {
    prints_cleanly("sort-many-texts", MANY_TEXTS, &"True 15000 0 0\n".repeat(6))
}

/// Lists of every shape the compiler sorts by comparing elements where they are (roadmap
/// 1.7.144): in order, falling, with new elements at the end, and short; and one with none of
/// these. Each is sorted both ways, by an item and as pairs, with many equal keys and with NaNs,
/// and checked for the order Python gives, a NaN last, and for a stable order of equal keys.
const SHAPES: &str = r#"
from math import nan


def number(shape: str, at: int, count: int) -> int:
    mixed = at * 7919 % 101
    if shape == "rising":
        return at // 3
    if shape == "falling":
        return count - at
    if shape == "new" and at < count - 1 - count // 20:
        return at // 3
    if shape == "new":
        return mixed * count // 303
    return mixed


def comes_after(a: float, b: float, reverse: bool) -> bool:
    if a != a or b != b:
        return a != a and b == b
    return a < b if reverse else a > b


def steady(values: list[tuple[float, int]], count: int, reverse: bool) -> bool:
    seen = [False for value in values]
    for at in range(count):
        seen[values[at][1]] = True
        if at > 0 and comes_after(values[at - 1][0], values[at][0], reverse):
            return False
        if at > 0 and not comes_after(values[at][0], values[at - 1][0], reverse):
            if values[at - 1][1] > values[at][1]:
                return False
    return all(seen) and len(values) == count


def ordered(values: list[tuple[str, int]], reverse: bool) -> bool:
    for at in range(1, len(values)):
        if values[at - 1] < values[at] if reverse else values[at - 1] > values[at]:
            return False
    return True


def main():
    for shape in ["rising", "falling", "new", "mixed"]:
        wrong = 0
        sizes = [size for size in range(36)] + [100, 700, 5000]
        for count in sizes:
            for gaps in [0, 1, 7]:
                floats: list[tuple[float, int]] = []
                texts: list[tuple[str, int]] = []
                for at in range(count):
                    key = number(shape, at, count)
                    gap = gaps > 0 and (at + 1) % (gaps * gaps * 13) == 0
                    floats.append((nan if gap else key / 2, at))
                    texts.append((f"{key:05d}", count - at))
                for reverse in [False, True]:
                    one = sorted(floats, key=lambda pair: pair[0], reverse=reverse)
                    two = [pair for pair in floats]
                    two.sort(key=lambda pair: (pair[0], 1), reverse=reverse)
                    three = sorted(texts, reverse=reverse)
                    four = sorted(texts, key=lambda pair: -pair[1], reverse=reverse)
                    places = [n + 1 if reverse else count - n for n in range(count)]
                    wrong += 0 if steady(one, count, reverse) else 1
                    wrong += 0 if steady(two, count, reverse) else 1
                    wrong += 0 if ordered(three, reverse) and len(three) == count else 1
                    wrong += 0 if [pair[1] for pair in four] == places else 1
        print(shape, wrong)
"#;

#[test]
fn every_shape_of_list_is_sorted_stably() -> io::Result<()> {
    prints_cleanly(
        "sort-keys-shapes",
        SHAPES,
        "rising 0\nfalling 0\nnew 0\nmixed 0\n",
    )
}
