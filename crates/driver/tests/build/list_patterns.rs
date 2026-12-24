//! Patterns on lists in `match` (roadmap 1.7.121.8). The expected output is what Python 3 prints
//! for the same program. The compile errors are in `tests/list_patterns.rs`.

use super::examples::prints;

/// Every shape of pattern on lists of numbers, text and values that own memory: a fixed length, a
/// `*rest` first, last and in the middle, nested patterns, guards, `|`, `T | None` and a capture
/// whose name holds a value already.
#[test]
fn lists_are_taken_apart_by_length_and_items() {
    let program = r#"
class Star(Struct):
    name: str
    mass: f64


def follow(line: str) -> str:
    match line.split():
        case []:
            return "nothing"
        case ["look"] | ["l"]:
            return "look"
        case ["go", where]:
            return "go " + where
        case ["take", first, *rest]:
            rest.append(first.copy())
            return f"take {rest}"
        case [*_, "please"]:
            return "polite"
        case _:
            return "what?"


def ends(xs: list[int]) -> str:
    match xs:
        case [only]:
            return f"one {only}"
        case [first, *middle, last] if first < last:
            return f"up {first} {middle} {last}"
        case [first, *_, last]:
            return f"down {first} {last}"
        case []:
            return "none"


def heaviest(stars: list[Star]) -> str:
    match stars:
        case [Star(name="Sol"), *_]:
            return "home"
        case [star]:
            return star.name + f" {star.mass}"
        case [_, Star(name, mass)]:
            return f"{name} {mass}"
        case _:
            return f"{len(stars)} stars"


def maybe(xs: list[tuple[int, bool]] | None) -> int:
    match xs:
        case None:
            return -1
        case [(n, True), *_]:
            return n
        case [] | [(_, False), *_]:
            return 0


def nested(rows: list[list[int]]) -> int:
    match rows:
        case [[a, b], [c, d]]:
            return a * d - b * c
        case [[a]]:
            return a
        case _:
            return 0


def main():
    for line in ["", "look", "l", "go north", "take a", "take a b c", "come here please", "sing"]:
        print(follow(line))
    for xs in [[1], [1, 2], [1, 5, 6, 9], [3, 1], [3, 2, 1]]:
        print(ends(xs))
    print(ends([]))
    print(heaviest([Star("Sol", 1.0), Star("Vega", 2.1)]), heaviest([Star("Vega", 2.1)]))
    print(heaviest([Star("Vega", 2.1), Star("Sol", 1.0)]), heaviest([]))
    print(maybe(None), maybe([]), maybe([(4, True), (5, False)]), maybe([(4, False)]))
    print(nested([[1, 2], [3, 4]]), nested([[7]]), nested([[1, 2, 3]]))
    rest = ["old"]
    match ["a", "b", "c"]:
        case ["x", *rest]:
            print("never")
        case ["a", *rest]:
            print(rest)
        case _:
            print("never")
    print(rest)
"#;
    prints(
        "list-patterns",
        program,
        "nothing\n\
         look\n\
         look\n\
         go north\n\
         take ['a']\n\
         take ['b', 'c', 'a']\n\
         polite\n\
         what?\n\
         one 1\n\
         up 1 [] 2\n\
         up 1 [5, 6] 9\n\
         down 3 1\n\
         down 3 1\n\
         none\n\
         home Vega 2.1\n\
         Sol 1.0 0 stars\n\
         -1 0 4 0\n\
         -2 7 0\n\
         ['b', 'c']\n\
         ['b', 'c']\n",
    )
    .unwrap();
}
