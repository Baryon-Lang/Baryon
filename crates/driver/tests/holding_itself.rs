//! Structs that hold themselves (decision 0076, roadmap 1.9.159): through a `list`, a `dict` or
//! a `T | None` a struct may hold itself, which is how a tree or a linked list is written; by
//! value, in a field, a tuple or a union, it would be infinitely large, and that is an error at
//! the class. A struct declared `Copy` cannot hold itself at all, since the `T | None` that
//! holds it is a box on the heap. Before, every such struct passed `check` and `build`
//! overflowed the compiler's stack.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001). The programs that build and
//! run are in `build/holding_itself.rs`.

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A struct that holds itself by value, directly, through another struct and a tuple, or
/// through a union, is an error naming the field the cycle starts from; so is a `Copy` struct
/// that holds itself through `T | None`. A tree that holds itself through every container,
/// and two structs that hold each other through a list and an optional, check clean.
#[test]
fn a_struct_holds_itself_only_through_a_container() {
    let program = r"
class Node(Struct):
    value: f64
    next: Node


class Pair(Struct):
    left: Leaf
    count: int


class Leaf(Struct):
    up: tuple[Pair, int]


class Shape(Struct):
    inner: Shape | Square


class Square(Struct):
    side: f64


class Marked(Struct, Copy):
    value: f64
    next: Marked | None


class Tree(Struct):
    name: str
    kids: list[Tree]
    named: dict[str, Tree]
    nested: list[list[Tree]]
    parent: Tree | None


class Team(Struct):
    members: list[Person]


class Person(Struct):
    team: Team | None
";
    let expected = r"
error: `Node` contains itself, so it would be infinitely large
 --> main.byn:1:7
  |
1 | class Node(Struct):
  |       ^^^^
  = note: through the field `next`; hold it through a `list`, a `dict` or `Node | None` instead

error: `Pair` contains itself, so it would be infinitely large
 --> main.byn:6:7
  |
6 | class Pair(Struct):
  |       ^^^^
  = note: through the field `left`; hold it through a `list`, a `dict` or `Pair | None` instead

error: `Leaf` contains itself, so it would be infinitely large
  --> main.byn:11:7
   |
11 | class Leaf(Struct):
   |       ^^^^
   = note: through the field `up`; hold it through a `list`, a `dict` or `Leaf | None` instead

error: `Shape` contains itself, so it would be infinitely large
  --> main.byn:15:7
   |
15 | class Shape(Struct):
   |       ^^^^^
   = note: through the field `inner`; hold it through a `list`, a `dict` or `Shape | None` instead

error: `Marked` is declared `Copy`, but it holds itself, so it is not a copy type
  --> main.byn:23:7
   |
23 | class Marked(Struct, Copy):
   |       ^^^^^^
   = note: a struct that holds itself keeps it on the heap, which a copy by its bits would free twice; remove `Copy`, and write `.copy()` where a second one is wanted";
    assert_eq!(
        check_one(program),
        expected.strip_prefix('\n').unwrap_or(expected)
    );
}

/// A boxed `T | None` local starts as null in the entry block, before any path assigns it. Its
/// drop at the end of `main` is guarded by a drop flag, since the loop that assigns it may run
/// zero times; at `-O2` LLVM may test the pointer before the flag, and without the null
/// Valgrind reported a branch on an uninitialised value in the release build, which the nightly
/// fuzzing run would count as a failure (roadmap 1.9.225).
#[test]
fn a_boxed_optional_local_starts_as_none() {
    let program = "
class Chain(Struct):
    value: str
    next: Chain | None


def link(n: int) -> Chain | None:
    return Chain(f\"v{n}\", None)


def main():
    for x in range(len(\"\")):
        c = link(x)
    print(\"done\")
";
    let mut session = Session::new();
    session.add_file("main.byn", program).unwrap();
    let module = session.compile(None, driver::Profile::Release).unwrap();
    let main = module
        .split("\ndefine ")
        .find(|function| function.contains("@main.main("))
        .unwrap();
    let entry = main.split("br label %bb0").next().unwrap();
    assert!(
        entry.contains("alloca ptr\n  store ptr null, ptr"),
        "{entry}"
    );
}

/// A local that holds a boxed `T | None` inside it, here a struct with one in a field, starts
/// zeroed in the entry block, which leaves the box null, for the reason of
/// [`a_boxed_optional_local_starts_as_none`] (roadmap 1.9.257).
#[test]
fn a_local_holding_a_boxed_optional_starts_zeroed() {
    let program = "
class Chain(Struct):
    value: str
    next: Chain | None


class Holder(Struct):
    item: Chain | None
    count: int


def main():
    for x in range(len(\"\")):
        h = Holder(Chain(f\"v{x}\", None), 0)
    print(\"done\")
";
    let mut session = Session::new();
    session.add_file("main.byn", program).unwrap();
    let module = session.compile(None, driver::Profile::Release).unwrap();
    let main = module
        .split("\ndefine ")
        .find(|function| function.contains("@main.main("))
        .unwrap();
    let entry = main.split("br label %bb0").next().unwrap();
    assert!(entry.contains(" zeroinitializer, ptr %_"), "{entry}");
}
