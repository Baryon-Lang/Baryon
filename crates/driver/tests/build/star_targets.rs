//! Star targets, `first, *rest = items`, and names in brackets, `[a, b] = pair` (roadmap
//! 1.9.2251), built and run. The ownership sweep runs star targets under Valgrind for every kind
//! of item that owns memory; `tests/star_targets.rs` holds what the check refuses.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// Items of a copy type are read, so the list, the array or the parameter stays usable, wherever
/// the star stands and however few items it takes. Python prints the same lines.
#[test]
fn a_star_takes_the_items_the_other_names_leave() {
    let program = r#"
class Star(Struct):
    band: str
    counts: list[int]

    def fill(self: InOut[Self], line: str):
        self.band, *words = line.split()
        first, *self.counts = [len(word) for word in words]
        print(first)


def total(values: list[f64]) -> f64:
    first, *rest = values
    return first + sum(rest) + f64(len(values))


def main():
    first, *rest = [1, 2, 3]
    print(first, rest)
    first, *rest = rest
    print(first, rest)
    first, *rest = rest
    print(first, rest)
    *start, last = [1, 2, 3]
    print(start, last)
    a, *middle, b, c = [1, 2, 3]
    print(a, middle, b, c)
    *every, = [1, 2]
    print(every)
    values = [1.0, 2.0, 3.0]
    print(total(values), values)
    x, *others = Array([1.5, 2.5, 3.5])
    others.append(4.5)
    print(x, others)
    label, *numbers, end = ("a", 1, 2, 5.5)
    print(label, numbers, end)
    (key, value), *pairs = [(1, 2.5), (2, 3.5)]
    print(key, value, pairs)
    head, *_ = [7, 8, 9]
    *_, tail = [7, 8, 9]
    print(head, tail)
    grid = [0, 0]
    table = {"k": [0]}
    grid[0], *table["k"] = [4, 5, 6]
    print(grid, table)
    star = Star("", [])
    star.fill("V a bc def")
    print(star.band, star.counts)
    out = Array.zeros(3)
    for i in prange(3):
        low, *more = [i, i + 1, i + 2]
        out[i] = f64(low + sum(more))
    print(out.sum())
"#;
    prints(
        "star-targets",
        program,
        "1 [2, 3]\n2 [3]\n3 []\n[1, 2] 3\n1 [] 2 3\n[1, 2]\n9.0 [1.0, 2.0, 3.0]\n\
         1.5 [2.5, 3.5, 4.5]\na [1, 2] 5.5\n1 2.5 [(2, 3.5)]\n7 9\n[4, 0] {'k': [5, 6]}\n1\n\
         V [2, 3]\n18.0\n",
    )
    .unwrap();
}

/// Items that own memory move out of the list, each is dropped once, also those of a name `*_`,
/// and a list the star's name takes over grows as any other. Python prints the same lines.
#[test]
fn a_star_takes_text_and_lists() {
    let program = r#"
def main():
    name, *columns = "vega 0.03 0.03 7.68".split()
    print(name, columns)
    *folders, file = "data/2026/m31.fits".split("/")
    folders.append("raw")
    print(folders, file)
    one, *none = ["x".upper()]
    print(one, none)
    head, *_ = "p q r".split()
    print(head)
    names = "a b c".split()
    first, *rest, last = names.copy()
    print(first, rest, last, names)
    for i in range(2):
        item, *left = f"n{i} m k".split()
        print(item, left)
    row, *rows = [[1], [2, 3], [4]]
    rows[0].append(5)
    print(row, rows)
"#;
    prints(
        "star-targets-text",
        program,
        "vega ['0.03', '0.03', '7.68']\n['data', '2026', 'raw'] m31.fits\nX []\np\n\
         a ['b'] c ['a', 'b', 'c']\nn0 ['m', 'k']\nn1 ['m', 'k']\n[1] [[2, 3, 5], [4]]\n",
    )
    .unwrap();
}

/// A list too short for the names without a star stops the program with both counts, whether its
/// items are copied or moved.
#[test]
fn a_list_too_short_for_the_other_names_panics() {
    for (name, items) in [("numbers", "[1]"), ("text", "\"one\".split()")] {
        let program = format!("def main():\n    a, *b, c = {items}\n    print(a, b, c)\n");
        let name = format!("star-too-few-{name}");
        let directory = package(&name, &[("main.byn", &program)]).unwrap();
        let (output, program) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&program).output().unwrap();
        assert_eq!(ran.status.code(), Some(101));
        assert_eq!(
            panic_report(&ran),
            "panic: not enough values to unpack (expected 2, got 1)\n  --> main.byn:2:5\n"
        );
    }
}

/// Names in brackets take a value apart as names in parentheses do, in an assignment, a loop, a
/// comprehension, a parallel loop and inside other names (issue #3279). Python prints the same
/// lines.
#[test]
fn names_in_brackets_unpack() {
    let program = r#"
def main():
    [a, b] = [1, 2]
    print(a, b)
    [first, *rest] = "x y z".split()
    print(first, rest)
    n, [p, q] = 1, ["u", "v"]
    print(n, p, q)
    for [i, j] in [(1, 2), (3, 4)]:
        print(i, j)
    for k, [i, j] in enumerate([[1, 2], [3, 4]]):
        print(k, i, j)
    print([i + j for [i, j] in [[1, 2], [3, 4]]])
    for [i, [j, k]], letter in zip([(1, (2, 3))], "s"):
        print(i, j, k, letter)
    table = {"dec": 38, "ra": 279}
    for [key, value] in table.items():
        print(key, value)
    for [count, key] in enumerate(table):
        print(count, key)
    names = ["s", "t"]
    [names[0], names[1]] = names[1].copy(), names[0].copy()
    print(names)
    out = Array.zeros(3)
    for i in prange(3):
        [low, high] = i, i + 1
        out[i] = f64(low + high)
    print(out.sum())
"#;
    prints(
        "names-in-brackets",
        program,
        "1 2\nx ['y', 'z']\n1 u v\n1 2\n3 4\n0 1 2\n1 3 4\n[3, 7]\n1 2 3 s\ndec 38\nra 279\n0 dec\n1 ra\n\
         ['t', 's']\n9.0\n",
    )
    .unwrap();
}
