//! Structs that hold themselves (decision 0076, roadmap 1.9.159), built and run: a tree through
//! a `list`, a folder through a `dict`, a grid through a list of lists, a linked list through
//! `T | None`, two structs that hold each other, one with `__del__`, and a generic tree. Each
//! such struct's drop and print is one function that calls itself, and its `T | None` is a box
//! on the heap. Before, `baryon build` overflowed the compiler's stack on any of them. The
//! program runs under Valgrind, where there is one, with nothing read after it is freed, freed
//! twice or lost. The ownership sweep's `tree`, `linked-list` and `boxed-optional` kinds take
//! the same structs through every site.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Every shape builds, prints, moves, replaces and drops its values: `__del__` runs once for
/// each node cut off and for the head at the end, and a value lent where `Link | None` is
/// borrowed is not freed by the callee.
#[test]
fn structs_that_hold_themselves_build_and_free_what_they_hold() {
    let directory = package("holding-itself", &[("main.byn", PROGRAM)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if there {
        Command::new("valgrind")
            .args([
                "--quiet",
                "--error-exitcode=99",
                "--leak-check=full",
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ])
            .arg(&executable)
            .output()
            .unwrap()
    } else {
        Command::new(&executable).output().unwrap()
    };
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED);
}

/// A linked list of a million links, and one whose links have `__del__`, are freed at the end
/// of `main` without one stack frame per link: the drop walks the chain in a loop. Before, the
/// drop recursed once per link and overflowed the 8 MB stack from about 200,000 links. Each
/// `__del__` runs once, front to back, and sees its own `next`. Not under Valgrind, which would
/// take minutes on a million allocations; the program above checks the same drop under it.
#[test]
fn a_million_links_are_dropped_in_a_loop() {
    let directory = package("holding-itself-deep", &[("main.byn", DEEP)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "n999999\n1000000\ndel 1000000 999999\ndel 750000 749999\ndel 500000 499999\n\
         del 250000 249999\ndel 0 none\n"
    );
}

/// The program of [`a_million_links_are_dropped_in_a_loop`].
const DEEP: &str = "\
class Link(Struct):
    name: str
    next: Link | None


class Noisy(Struct):
    value: int
    next: Noisy | None

    def __del__(self: InOut[Self]):
        if self.value % 250000 == 0:
            print(f\"del {self.value} {following(self)}\")


def following(noisy: Noisy) -> str:
    match noisy.next:
        case None:
            return \"none\"
        case after:
            return f\"{after.value}\"


def main():
    head = Link(\"start\", None)
    for i in range(1000000):
        head = Link(f\"n{i}\", head)
    print(head.name)
    noisy = Noisy(0, None)
    for i in range(1, 1000001):
        noisy = Noisy(i, noisy)
    print(noisy.value)
";

/// What [`PROGRAM`] prints, as Python prints the same values.
const EXPECTED: &str = "10 Node(value=1, kids=[Node(value=2, kids=[]), Node(value=3, kids=[Node(value=4, kids=[])])])\n2 c7\n5\n4 Link(name='n2', next=Link(name='n1', next=Link(name='n0', next=Link(name='a7', next=None))))\nn2 none\nx7\nPerson(name='bo7', team=Team(name='sub7', members=[]))\ndel 2\ndel 3\ncut\n4 z7\ndel 1\n";

/// The program of [`structs_that_hold_themselves_build_and_free_what_they_hold`].
const PROGRAM: &str = "\
class Node(Struct):
    value: int
    kids: list[Node]


class Folder(Struct):
    name: str
    children: dict[str, Folder]


class Grid(Struct):
    value: int
    rows: list[list[Grid]]


class Link(Struct):
    name: str
    next: Link | None


class Team(Struct):
    name: str
    members: list[Person]


class Person(Struct):
    name: str
    team: Team | None


class Noisy(Struct):
    value: int
    next: Noisy | None

    def __del__(self: InOut[Self]):
        print(f\"del {self.value}\")


class Tree[T](Struct):
    item: T
    kids: list[Tree[T]]


def total(node: Node) -> int:
    count = node.value
    for kid in node.kids:
        count += total(kid)
    return count


def length(link: Link) -> int:
    match link.next:
        case None:
            return 1
        case rest:
            return 1 + length(rest)


def size[T](tree: Tree[T]) -> int:
    count = 1
    for kid in tree.kids:
        count += size(kid)
    return count


def name_of(link: Link | None) -> str:
    if link is None:
        return \"none\"
    return link.name.copy()


def take(link: Owned[Link]) -> str:
    return link.name.copy()


def main():
    k = 7
    node = Node(1, [])
    node.kids.append(Node(2, []))
    node.kids.append(Node(3, [Node(4, [])]))
    print(total(node), node)
    root = Folder(f\"root{k}\", {})
    root.children[\"a\"] = Folder(f\"a{k}\", {})
    root.children[\"b\"] = Folder(f\"b{k}\", {\"c\": Folder(f\"c{k}\", {})})
    print(len(root.children), root.children[\"b\"].children[\"c\"].name)
    grid = Grid(1, [[Grid(2, [])], [Grid(3, []), Grid(4, [[Grid(5, [])]])]])
    print(grid.rows[1][1].rows[0][0].value)
    head = Link(f\"a{k}\", None)
    for i in range(3):
        head = Link(f\"n{i}\", head)
    print(length(head), head)
    print(name_of(head), name_of(None))
    head.next = Link(f\"x{k}\", Link(f\"y{k}\", None))
    rest = head.next
    if rest is not None:
        print(take(rest))
    team = Team(f\"core{k}\", [Person(f\"ada{k}\", None), Person(f\"bo{k}\", Team(f\"sub{k}\", []))])
    print(team.members[1])
    noisy = Noisy(1, Noisy(2, Noisy(3, None)))
    noisy.next = None
    print(\"cut\")
    tree = Tree(f\"r{k}\", [Tree(f\"x{k}\", []), Tree(f\"y{k}\", [Tree(f\"z{k}\", [])])])
    print(size(tree), tree.kids[1].kids[0].item)
";
