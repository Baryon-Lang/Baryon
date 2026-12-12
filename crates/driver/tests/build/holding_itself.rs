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
    let ran = checked(&executable).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED);
}

/// Runs `executable` under Valgrind, where there is one, with any memory error or definite leak
/// an exit status of 99; or on its own where there is none.
///
/// # Errors
///
/// Fails when the program cannot be run.
pub(super) fn checked(executable: &std::path::Path) -> std::io::Result<std::process::Output> {
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    if there {
        Command::new("valgrind")
            .args([
                "--quiet",
                "--error-exitcode=99",
                "--leak-check=full",
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ])
            .arg(executable)
            .output()
    } else {
        Command::new(executable).output()
    }
}

/// Two structs that hold each other drop in a loop too, each value's `__del__` before what it
/// holds, as Python runs them: `A0`, `B0`, `A1`, `B1` (roadmap 1.9.221). So do chains through a
/// struct held by value and through a tuple, each freed once, under Valgrind.
#[test]
fn structs_that_hold_each_other_drop_in_order() {
    let directory = package("holding-each-other", &[("main.byn", EACH_OTHER)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = checked(&executable).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "built\ndel A0\ndel B0\ndel A1\ndel B1\n"
    );
}

/// The program of [`structs_that_hold_each_other_drop_in_order`].
const EACH_OTHER: &str = "\
class A(Struct):
    n: int
    b: B | None

    def __del__(self: InOut[Self]):
        print(f\"del A{self.n}\")


class B(Struct):
    n: int
    a: A | None

    def __del__(self: InOut[Self]):
        print(f\"del B{self.n}\")


class Inner(Struct):
    label: str
    next: Outer | None


class Outer(Struct):
    inner: Inner
    value: int


class Tup(Struct):
    rest: tuple[str, Tup | None]


def main():
    head = A(0, B(0, A(1, B(1, None))))
    outer = Outer(Inner(\"i1\", Outer(Inner(\"i0\", None), 0)), 1)
    tup = Tup((\"t1\", Tup((\"t0\", None))))
    print(\"built\")
";

/// A chain of a million links through two structs that hold each other, through a struct held
/// by value and through a tuple drops in a loop, without a stack frame per link, as one
/// through a struct's own field does (roadmap 1.9.221). Before, each overflowed the stack from
/// 100,000 to 200,000 links in a debug build. Not under Valgrind, as for the test below.
#[test]
fn a_million_links_through_other_types_are_dropped_in_a_loop() {
    let directory = package("holding-itself-through", &[("main.byn", THROUGH)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "a\n999999\n999999\n");
}

/// The program of [`a_million_links_through_other_types_are_dropped_in_a_loop`].
const THROUGH: &str = "\
class A(Struct):
    name: str
    b: B | None


class B(Struct):
    tag: str
    a: A | None


class Inner(Struct):
    label: str
    next: Outer | None


class Outer(Struct):
    inner: Inner
    value: int


class Tup(Struct):
    rest: tuple[int, Tup | None]


def main():
    head = A(\"a\", None)
    for i in range(1000000):
        head = A(\"a\", B(\"b\", head))
    print(head.name)
    outer = Outer(Inner(\"start\", None), 0)
    for i in range(1, 1000000):
        outer = Outer(Inner(\"i\", outer), i)
    print(outer.value)
    tup = Tup((0, None))
    for i in range(1, 1000000):
        tup = Tup((i, tup))
    print(tup.rest[0])
";

/// A tree drops each node's `__del__` before its children's, left before right, as Python
/// runs them, and every node is freed once under Valgrind (roadmap 1.9.254). So does a tree
/// whose left spine has a leaf on every right, which keeps more children waiting than the
/// worklist holds on the stack, so it moves to the heap and grows (roadmap 1.9.279).
#[test]
fn trees_and_alternating_chains_drop_in_order() {
    let directory = package("holding-itself-tree", &[("main.byn", TREE)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = checked(&executable).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "built\ndel 0\ndel 1\ndel 3\ndel 4\ndel 2\ndel 5\n\
         del 300\ndel 200\ndel 100\ndel 0\ndel -100\ndel -200\ndel -300\nspine\ndel 6\n"
    );
}

/// The program of [`trees_and_alternating_chains_drop_in_order`].
const TREE: &str = "\
class Node(Struct):
    key: int
    left: Node | None
    right: Node | None

    def __del__(self: InOut[Self]):
        print(f\"del {self.key}\")


class Spine(Struct):
    key: int
    left: Spine | None
    right: Spine | None

    def __del__(self: InOut[Self]):
        if self.key % 100 == 0:
            print(f\"del {self.key}\")


def main():
    tree = Node(0, Node(1, Node(3, None, None), Node(4, None, None)), Node(2, None, Node(5, None, None)))
    print(\"built\")
    tree = Node(6, None, None)
    root = Spine(0, None, None)
    for i in range(1, 301):
        root = Spine(i, root, Spine(-i, None, None))
    root = Spine(1, None, None)
    print(\"spine\")
";

/// Chains that switch link field or cycle at every link, and a cycle through five types, drop
/// in a loop at a million links: a tree filled low, high, low, high, which takes its `left`
/// and its `right` in turn, two cycles back to one struct taken in turn, and a cycle through
/// five struct types. Before, each overflowed the stack from 100,000 to 300,000 links in a
/// debug build (roadmap 1.9.254). So does a tree whose left spine has a leaf on every right,
/// which overflowed from 200,000 nodes (roadmap 1.9.279). Not under Valgrind, as for the test
/// below.
#[test]
fn a_million_links_that_switch_path_are_dropped_in_a_loop() {
    let directory = package("holding-itself-switching", &[("main.byn", SWITCHING)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "999999\n999999\n999999\n999999\n"
    );
}

/// The program of [`a_million_links_that_switch_path_are_dropped_in_a_loop`].
const SWITCHING: &str = "\
class Node(Struct):
    key: int
    left: Node | None
    right: Node | None


class A(Struct):
    key: int
    b: B | None
    c: C | None


class B(Struct):
    a: A | None


class C(Struct):
    a: A | None


class T0(Struct):
    key: int
    n: T1 | None


class T1(Struct):
    n: T2 | None


class T2(Struct):
    n: T3 | None


class T3(Struct):
    n: T4 | None


class T4(Struct):
    n: T0 | None


def main():
    root = Node(0, None, None)
    for i in range(1, 1000000):
        if i % 2 == 0:
            root = Node(i, root, None)
        else:
            root = Node(i, None, root)
    print(root.key)
    a = A(0, None, None)
    for i in range(1, 1000000):
        if i % 2 == 0:
            a = A(i, B(a), None)
        else:
            a = A(i, None, C(a))
    print(a.key)
    t = T0(0, None)
    for i in range(1, 1000000):
        t = T0(i, T1(T2(T3(T4(t)))))
    print(t.key)
    spine = Node(0, None, None)
    for i in range(1, 1000000):
        spine = Node(i, spine, Node(-i, None, None))
    print(spine.key)
";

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
