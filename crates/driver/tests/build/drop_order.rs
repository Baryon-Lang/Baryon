//! The drop of structs that hold themselves in Python's order, and in a loop through every
//! holder (decision 0076): a link's whole chain is dropped where the link is declared, before the
//! fields after it (roadmap 1.9.283); a struct held by value runs its `__del__` before its
//! fields, so it sees its links set (roadmap 1.9.281); and a link inside a union member or a
//! `T | None` held by value is followed by the loop, not by a call (roadmap 1.9.282).

use super::holding_itself::checked;
use super::{baryon_build, package, stderr};
use std::process::Command;

/// Each `__del__` runs where Python's does: the node's, then its fields' in declared order, a
/// link's whole chain at the link, under Valgrind with nothing lost or freed twice.
#[test]
fn fields_drop_in_declared_order_around_links() {
    let directory = package("drop-order", &[("main.byn", ORDER)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = checked(&executable).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    // CPython 3.13 prints these lines for the same classes.
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "built\ndel node l.a\ndel l.a\ndel node ll.a\ndel ll.a\ndel ll.b\ndel ll.c\ndel l.b\n\
         del l.c\ncut left\ninner\ndel outer 1 next is set\ndel inner a next is set\n\
         del outer 2 next is set\ndel inner b next is set\ndel outer 3 next is None\n\
         del inner c next is None\ntuple\ndel pair 1 next is set\ndel pair 2 next is None\n\
         end\ndel node r.a\ndel r.a\ndel r.b\ndel node q.a\ndel q.a\ndel q.b\ndel q.c\n\
         del r.c\n"
    );
}

/// The program of [`fields_drop_in_declared_order_around_links`].
const ORDER: &str = "\
class Tk(Struct):
    name: str

    def __del__(self: InOut[Self]):
        print(\"del\", self.name)


class Node(Struct):
    a: Tk
    left: Node | None
    b: Tk
    right: Node | None
    c: Tk

    def __del__(self: InOut[Self]):
        print(\"del node\", self.a.name)


class Inner(Struct):
    label: str
    next: Outer | None

    def __del__(self: InOut[Self]):
        if self.next is None:
            print(\"del inner\", self.label, \"next is None\")
        else:
            print(\"del inner\", self.label, \"next is set\")


class Outer(Struct):
    id: i64
    inner: Inner

    def __del__(self: InOut[Self]):
        if self.inner.next is None:
            print(\"del outer\", self.id, \"next is None\")
        else:
            print(\"del outer\", self.id, \"next is set\")


class Pair(Struct):
    id: i64
    rest: tuple[str, Pair | None]

    def __del__(self: InOut[Self]):
        if self.rest[1] is None:
            print(\"del pair\", self.id, \"next is None\")
        else:
            print(\"del pair\", self.id, \"next is set\")


def node(n: str, left: Owned[Node | None], right: Owned[Node | None]) -> Node:
    return Node(Tk(n + \".a\"), left, Tk(n + \".b\"), right, Tk(n + \".c\"))


def outers():
    o = Outer(1, Inner(\"a\", Outer(2, Inner(\"b\", Outer(3, Inner(\"c\", None))))))
    print(\"inner\")


def pairs():
    p = Pair(1, (\"x\", Pair(2, (\"y\", None))))
    print(\"tuple\")


def main():
    root = node(\"r\", node(\"l\", node(\"ll\", None, None), None), node(\"q\", None, None))
    print(\"built\")
    root.left = None
    print(\"cut left\")
    outers()
    pairs()
    print(\"end\")
";

/// A million links through a union member held by value, the shape of an expression tree, and
/// a million through a tuple in a `T | None`, drop in a loop: each overflowed the stack from
/// 20,000 and 200,000 links in a debug build.
#[test]
fn links_in_a_union_or_an_optional_tuple_drop_in_a_loop() {
    let directory = package("drop-holders", &[("main.byn", HOLDERS)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "built 1000000\ndropped\nbuilt 1000000\ndropped\n"
    );
    let small = package(
        "drop-holders-small",
        &[("main.byn", &HOLDERS.replace("1000000", "100"))],
    )
    .unwrap();
    let (output, executable) = baryon_build(&small).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = checked(&executable).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
}

/// The program of [`links_in_a_union_or_an_optional_tuple_drop_in_a_loop`].
const HOLDERS: &str = "\
class Num(Struct):
    value: f64


class Neg(Struct):
    inner: Wrap | None


class Wrap(Struct):
    expr: Expr


Expr = Num | Neg


class OT(Struct):
    key: i64
    rest: tuple[i64, OT | None] | None


def unions(n: i64):
    e: Expr = Num(1.0)
    for i in range(n):
        e = Neg(Wrap(e))
    print(\"built\", n)
    e = Num(2.0)
    print(\"dropped\")


def tuples(n: i64):
    o: OT | None = None
    for i in range(n):
        o = OT(i, (i, o))
    print(\"built\", n)
    o = None
    print(\"dropped\")


def main():
    unions(1000000)
    tuples(1000000)
";

/// An error caught by `except E as e:` is dropped at the end of its block, where Python deletes
/// `e` (roadmap 1.9.307, card 151), and also when the block returns; a block that moves it out
/// leaves nothing to drop. Before, it was dropped at the end of the function. List and tuple
/// items drop first to last, as the reference documents, and locals last declared first.
/// Under Valgrind.
#[test]
fn a_caught_error_drops_at_the_end_of_its_block() {
    let directory = package("caught-drop", &[("main.byn", CAUGHT)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = checked(&executable).unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "caught\nLog 9\nafter the block\ncaught in a return\nLog 8\nreturned\nkept\nLog 0\n\
         after the kept block\nend of kept\nLog 7\nLog 4\nLog 5\nLog 1\nLog 2\n"
    );
}

/// The program of [`a_caught_error_drops_at_the_end_of_its_block`].
const CAUGHT: &str = "\
class Log(Struct):
    n: i64

    def __del__(self: InOut[Self]):
        print(\"Log\", self.n)


class Failed(Exception):
    log: Log


def fail(n: i64) -> Raises[i64, Failed]:
    raise Failed(Log(n))


def caught():
    try:
        fail(9)
    except Failed as e:
        print(\"caught\")
    print(\"after the block\")


def returns() -> i64:
    try:
        fail(8)
    except Failed as e:
        print(\"caught in a return\")
        return 1
    return 0


def kept():
    keep = Log(0)
    try:
        fail(7)
    except Failed as e:
        print(\"kept\")
        keep = e.log
    print(\"after the kept block\")
    keep.n = 7
    print(\"end of kept\")


def items():
    xs = [Log(1), Log(2)]
    t = (Log(4), Log(5))


def main():
    caught()
    returns()
    print(\"returned\")
    kept()
    items()
";

/// 50,000 levels of nesting through a `list` and through a `dict` drop in a debug build
/// (roadmap 1.9.308, issue #1032). Since the drop loop of #1021, each level called a `release`
/// that kept 32 worklist entries on its stack, though a struct with no link never uses one, and
/// a debug build overflowed the stack at about 13,000 levels; it reaches about 160,000 now.
#[test]
fn deep_nesting_through_lists_and_dicts_drops_in_a_debug_build() {
    let directory = package("nesting-depth", &[("main.byn", NESTING)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "built\n");
}

/// The program of [`deep_nesting_through_lists_and_dicts_drops_in_a_debug_build`].
const NESTING: &str = "\
class Listed(Struct):
    id: int
    kids: list[Listed]


class Mapped(Struct):
    id: int
    kids: dict[int, Mapped]


def main():
    listed = Listed(0, [])
    mapped = Mapped(0, {})
    for i in range(50000):
        listed = Listed(i, [listed])
        mapped = Mapped(i, {i: mapped})
    print(\"built\")
";
