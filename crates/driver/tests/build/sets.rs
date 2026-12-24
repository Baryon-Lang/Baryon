//! Sets (roadmap 1.7.97), built and run: displays, `set()`, comprehensions, `in`, `len`, `add`,
//! `remove`, `discard`, `update`, `clear`, `copy`, the operators `|`, `&`, `-` and `^`, in place
//! too, the comparisons, loops in insertion order, printing, and the panic for a missing element.
//! Python gives the same sets for every program here. Its order of printing differs, since a
//! Python set keeps none.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds the one-file package `name` from `text`, runs it, and returns what it printed, its
/// exit code and its panic report, after checking that the build succeeded.
///
/// # Errors
///
/// When writing the package or starting `baryon` or the program fails.
fn run(name: &str, text: &str) -> io::Result<(String, Option<i32>, String)> {
    let directory = package(name, &[("main.byn", text)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output()?;
    Ok((
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        ran.status.code(),
        panic_report(&ran),
    ))
}

/// Displays, `len`, `in`, the operators, the comparisons, `add` twice, `remove`, `discard`, the
/// operators in place, `update` and `clear`. Elements keep the order they were added in, and an
/// element added again keeps its place.
#[test]
fn set_operations_build_and_run() {
    let program = r"
def grow(s: InOut[set[int]], n: int):
    s.add(n)


def main():
    a = {1, 2, 3, 2}
    b = {3, 4}
    print(a, len(a), 2 in a, 9 not in a)
    print(a | b, a & b, a - b, a ^ b)
    print(a <= b, {3} <= b, {3} < b, b >= {3}, b > b, a != b, a == {3, 2, 1})
    a.add(9)
    a.add(1)
    a.remove(2)
    a.discard(2)
    a.discard(3)
    print(a)
    a |= b
    a.update({10, 9})
    print(a)
    a &= {10, 4, 1}
    print(a)
    a ^= {4, 5}
    a -= {1}
    grow(a, 77)
    for x in a:
        print(x)
    a.clear()
    print(a, len(a) == 0)
";
    let (printed, status, report) = run("set-operations", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(
        printed,
        r"{1, 2, 3} 3 True True
{1, 2, 3, 4} {3} {1, 2} {1, 2, 4}
False True True True False True True
{1, 9}
{1, 9, 3, 4, 10}
{1, 4, 10}
10
5
77
set() True
"
    );
    assert_eq!(status, Some(0));
}

/// Elements of every kind: text that is computed, tuples that hold text, enum members, `bool`
/// and a narrow integer. `add` leaves the variable it is given usable.
#[test]
fn sets_of_text_tuples_and_enums_build_and_run() {
    let program = r#"
class Color(Enum):
    RED = 1
    BLUE = 2


def main():
    names: set[str] = set()
    print(names)
    name = "ada" + "x"
    names.add(name)
    names.add(name)
    names.add("bob" + name)
    print(names, name, name in names)
    names &= {"adax", "zed"}
    print(names)
    pairs = {(1, "a"), (2, "b"), (1, "a")}
    more = pairs.copy()
    more.add((3, "c"))
    pairs.remove((1, "a"))
    print(pairs, more, more - pairs, (2, "b") in pairs)
    print({Color.RED, Color.BLUE}, {True, False, True})
    small: set[u8] = {1, 200}
    print(small == {1, 200}, small | {3})
"#;
    let (printed, status, report) = run("set-elements", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(
        printed,
        r"set()
{'adax', 'bobadax'} adax True
{'adax'}
{(2, 'b')} {(1, 'a'), (2, 'b'), (3, 'c')} {(1, 'a'), (3, 'c')} True
{Color.RED, Color.BLUE} {True, False}
True {1, 200, 3}
"
    );
    assert_eq!(status, Some(0));
}

/// `set(xs)` and a set comprehension over a list, a range, text, a dict and another set, and a set
/// turned back into a list, in order or sorted.
#[test]
fn sets_are_built_from_what_a_loop_goes_over() {
    let program = r#"
def main():
    words = ["b", "a", "b", "c"]
    unique = set(words)
    print(unique, sorted(unique), list(unique), words)
    print({len(w) for w in words}, {w for w in words if w != "a"}, {w + "!" for w in words})
    print(set(range(5)), set("hello"), {c for c in "hello"}, set((4, 4)))
    ages = {"ada": 36, "bob": 41}
    print(set(ages), set(ages.keys()), set(ages.values()), set(unique))
    print({x * x for x in unique_lengths(words)}, set(zip([1, 1], [2, 2])))


def unique_lengths(words: list[str]) -> set[int]:
    return {len(w) for w in words}
"#;
    let (printed, status, report) = run("set-calls", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(
        printed,
        r"{'b', 'a', 'c'} ['a', 'b', 'c'] ['b', 'a', 'c'] ['b', 'a', 'b', 'c']
{1} {'b', 'c'} {'b!', 'a!', 'c!'}
{0, 1, 2, 3, 4} {'h', 'e', 'l', 'o'} {'h', 'e', 'l', 'o'} {4}
{'ada', 'bob'} {'ada', 'bob'} {36, 41} {'b', 'a', 'c'}
{1} {(1, 2)}
"
    );
    assert_eq!(status, Some(0));
}

/// A set as a struct's field, a dict's value, a list's element and an optional, each changed in
/// place, and a walk of a graph that marks what it has seen.
#[test]
fn sets_live_in_fields_dicts_lists_and_optionals() {
    let program = r#"
class Graph(Struct):
    edges: dict[str, set[str]]
    seen: set[str]

    def link(self: InOut[Self], a: str, b: str):
        if a not in self.edges:
            self.edges[a] = set()
        self.edges[a].add(b)
        self.seen |= {a.copy(), b.copy()}


def walk(graph: Graph, at: str, seen: InOut[set[str]]):
    if at in seen:
        return
    seen.add(at)
    if at in graph.edges:
        for next_one in graph.edges[at]:
            walk(graph, next_one, seen)


def above(n: int) -> set[int] | None:
    if n > 1:
        return {n}
    return None


def main():
    graph = Graph({}, set())
    graph.link("a", "b")
    graph.link("b", "c")
    graph.link("c", "a")
    graph.link("d", "a")
    seen: set[str] = set()
    walk(graph, "a", seen)
    print(seen, graph.seen - seen)
    print(graph)
    other = graph.copy()
    other.seen.clear()
    print(len(other.seen), len(graph.seen))
    rows = [{1}, {2, 3}]
    rows[0].add(9)
    rows[1] -= {2}
    print(rows)
    found = above(3)
    if found is not None:
        found |= {4}
        print(found, 3 in found)
    print(above(0))
"#;
    let (printed, status, report) = run("set-holders", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(
        printed,
        r"{'a', 'b', 'c'} {'d'}
Graph(edges={'a': {'b'}, 'b': {'c'}, 'c': {'a'}, 'd': {'a'}}, seen={'a', 'b', 'c', 'd'})
0 4
[{1, 9}, {3}]
{3, 4} True
None
"
    );
    assert_eq!(status, Some(0));
}

/// The methods that name an operator, on variables and on sets made for the call, of integers and
/// of text (roadmap 1.7.102). `isdisjoint` stops at the first element both sets hold.
#[test]
fn named_methods_do_what_the_operators_do() {
    let program = r#"
def names(count: int) -> set[str]:
    return {f"star {i}" for i in range(count)}


def main():
    a = {1, 2, 3}
    b = {3, 4}
    print(a.union(b), a.intersection(b), a.difference(b), a.symmetric_difference(b))
    print(a.issubset(b), {3}.issubset(b), a.issuperset({1, 2}), a.isdisjoint(b), a.isdisjoint({9}))
    print(a.isdisjoint(set()), a.union(set()) == a, a.isdisjoint(a), a.issubset(a))
    a.intersection_update({2, 3, 5})
    print(a)
    a.symmetric_difference_update({2, 9})
    a.difference_update({3})
    print(a, a.union(b).difference({4}))
    known = names(4)
    print(known.union(names(5)), names(3).intersection(known), names(2).isdisjoint(known))
    known.difference_update(names(2))
    print(known, known.isdisjoint(names(2)), names(3).union({"star 9"}).issuperset(names(1)))
    print(len(names(5).intersection(names(4)).difference(names(1))))
"#;
    let (printed, status, report) = run("set-named-methods", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(
        printed,
        r"{1, 2, 3, 4} {3} {1, 2} {1, 2, 4}
False True True False True
True True False True
{2, 3}
{9} {9, 3}
{'star 0', 'star 1', 'star 2', 'star 3', 'star 4'} {'star 0', 'star 1', 'star 2'} False
{'star 2', 'star 3'} True True
3
"
    );
    assert_eq!(status, Some(0));
}

/// `pop` hands over the newest element, whose memory is the caller's from then on, and a set that
/// is emptied, filled and copied after it is whole.
#[test]
fn pop_takes_the_newest_element() {
    let program = r#"
def newest(names: InOut[set[str]]) -> str:
    return names.pop()


def main():
    names = {f"star {i}" for i in range(6)}
    names.remove("star 4")
    kept = [names.pop(), newest(names)]
    names.pop()
    print(kept, names, len(names))
    names.add(kept[0])
    again = names.copy()
    names.add("Vega")
    print(names, again, "star 3" in names)
    pairs = {(1, "a"), (2, "b")}
    number, letter = pairs.pop()
    print(number, letter, pairs)
    work = {1}
    total = 0
    while len(work) > 0:
        n = work.pop()
        total += 1
        if n < 100:
            work |= {2 * n, 3 * n}
    print(total)
    many = set(range(1000))
    for i in range(100_000):
        many.add(many.pop() + 1)
    print(len(many), sum(list(many)))
    while len(many) > 0:
        many.pop()
    print(many, 0 in many)
"#;
    let (printed, status, report) = run("set-pop", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(
        printed,
        r"['star 5', 'star 3'] {'star 0', 'star 1'} 2
{'star 0', 'star 1', 'star 5', 'Vega'} {'star 0', 'star 1', 'star 5'} False
2 b {(1, 'a')}
109
1000 599500
set() False
"
    );
    assert_eq!(status, Some(0));
}

/// `remove` of an element that is not there, and `pop` of an empty set, panic as Python's
/// `KeyError` does. The missing element is named the way Python's `repr` writes it.
#[test]
fn removing_a_missing_element_panics_naming_it() {
    let cases = [
        (
            "    s = {\"Ar\"}\n    s.remove(\"Xe\")\n",
            "panic: 'Xe' is not in the set\n  --> main.byn:3:5\n",
        ),
        (
            "    s = {(1, True)}\n    s.remove((3, True))\n",
            "panic: (3, True) is not in the set\n  --> main.byn:3:5\n",
        ),
        (
            "    s: set[str] = set()\n    print(s.pop())\n",
            "panic: pop from an empty set\n  --> main.byn:3:11\n",
        ),
    ];
    for (index, (body, expected)) in cases.into_iter().enumerate() {
        let program = format!("def main():\n{body}");
        let (printed, status, report) = run(&format!("set-panic-{index}"), &program).unwrap();
        assert_eq!(printed, "");
        assert_eq!(status, Some(101), "{report}");
        assert_eq!(report, expected);
    }
}
