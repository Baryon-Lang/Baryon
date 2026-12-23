//! Functions that call themselves, in release builds (issue #2319, roadmap 1.9.1437): `clang` 15
//! to 17 kept a stale result of such a call after a change to what it reads, so a `--release`
//! build printed a wrong answer. The backend's `cycles` module says why and how it is prevented.
//!
//! CI's Linux `clang` does not have the fault, so there these tests check only that the way round
//! it breaks nothing. On macOS they run through Apple's `clang`, whose versions are its own; the
//! test writes which one it used, and whether it has the fault, into the log.

use super::{BARYON, build_runtime, package, stderr};
use std::io::{self, Write as _};
use std::process::Command;

/// A program whose recursive functions read a tree, before and after a change to a node two
/// levels down: a function, a method, two functions that call each other, a generic function,
/// one that can fail, and one that `__del__` calls. Others change the tree through `InOut`,
/// alone and as two that call each other.
const PROGRAM: &str = "\
class Node(Struct):
    value: i64
    kids: list[Node]

    def weight(self) -> i64:
        total = self.value
        for kid in self.kids:
            total += kid.weight()
        return total


class Holder(Struct):
    node: Node

    def __del__(self: InOut[Self]) -> None:
        print(\"dropped\", even(self.node), count(self.node))


def leaf(value: i64) -> Node:
    return Node(value, [])


def tree() -> Node:
    return Node(1, [Node(2, [Node(4, [leaf(8)])]), leaf(3)])


def count(node: Node) -> i64:
    total = 1
    for kid in node.kids:
        total += count(kid)
    return total


def even(node: Node) -> i64:
    total = 0
    for kid in node.kids:
        total += odd(kid)
    return total


def odd(node: Node) -> i64:
    total = node.value
    for kid in node.kids:
        total += even(kid)
    return total


def raise_all(node: InOut[Node], by: i64) -> None:
    node.value += by
    for index in range(len(node.kids)):
        raise_all(node.kids[index], by)


def up(node: InOut[Node]) -> None:
    node.value += 1
    for index in range(len(node.kids)):
        down(node.kids[index])


def down(node: InOut[Node]) -> None:
    node.value -= 1
    for index in range(len(node.kids)):
        up(node.kids[index])


def deepest[T: Copy](node: Node, value: T, depth: i64) -> tuple[T, i64]:
    best = depth
    for kid in node.kids:
        _, found = deepest(kid, value, depth + 1)
        best = max(best, found)
    return (value, best)


def checked(node: Node) -> Raises[i64, ValueError]:
    if node.value < 0:
        raise ValueError(\"negative\")
    total = node.value
    for kid in node.kids:
        total += checked(kid)
    return total


def main() -> Raises[None, ValueError]:
    root = tree()
    print(\"count\", count(root))
    root.kids[0].kids[0] = leaf(4)
    print(\"count\", count(root))
    print(\"weight\", root.weight())
    root.kids[0].kids[0].value = 40
    print(\"weight\", root.weight())
    print(\"even\", even(root))
    root.kids[0].kids[0].kids.append(leaf(16))
    print(\"even\", even(root), odd(root))
    root.kids[0].kids[0].kids[0].value = 5
    print(\"odd\", odd(root))
    before = root.kids[0].kids[0].value
    raise_all(root, 100)
    print(\"raised\", before, root.kids[0].kids[0].value, root.kids[0].kids[0].kids[0].value)
    root.kids[0].kids[0].value = 7
    raise_all(root, 1)
    print(\"raised\", root.kids[0].kids[0].value, root.weight())
    up(root)
    inner = root.kids[0].kids[0].value
    down(root)
    print(\"up and down\", inner, root.kids[0].kids[0].value)
    print(\"deepest\", deepest(root, 1.5, 0))
    root.kids[1].kids.append(tree())
    print(\"deepest\", deepest(root, 1.5, 0))
    print(\"checked\", checked(root))
    root.kids[1].kids[0].kids[0].value = -1
    try:
        print(\"checked\", checked(root))
    except ValueError as error:
        print(\"refused\", error)
    holder = Holder(root)
    holder.node.kids[1].kids[0] = leaf(9)
    print(\"held\", count(holder.node))
";

/// What [`PROGRAM`] prints, worked out from the tree by hand and the same as in a debug build,
/// where `clang` optimizes nothing.
const EXPECTED: &str = "\
count 5
count 4
weight 10
weight 46
even 5
even 21 41
odd 41
raised 40 140 105
raised 8 423
up and down 9 8
deepest (1.5, 3)
deepest (1.5, 5)
checked 441
refused ValueError(message='negative')
held 6
dropped 313 6
";

/// The same fault in C, without Baryon: the tree has 3 nodes, then 2, so the program exits with
/// status 1 when `clang` compiles it correctly.
const IN_C: &str = "\
struct node { long count; struct node *kids; };
long nodes(const struct node *node) {
  long total = 1;
  for (long i = 0; i < node->count; i++) total += nodes(&node->kids[i]);
  return total;
}
int main(void) {
  struct node leaf = {0, 0}, kid = {1, &leaf}, root = {1, &kid};
  long before = nodes(&root);
  kid.count = 0;
  return (int)(before - nodes(&root));
}
";

/// The first line of `clang --version`, and whether that `clang` miscompiles [`IN_C`].
fn describe_clang() -> io::Result<String> {
    let version = Command::new("clang").arg("--version").output()?;
    let version = String::from_utf8_lossy(&version.stdout).into_owned();
    let version = version
        .lines()
        .next()
        .unwrap_or("clang of no known version");
    let directory = package("recursion-in-c", &[("nodes.c", IN_C)])?;
    let program = directory.join("nodes");
    let compiled = Command::new("clang")
        .arg("-O2")
        .arg(directory.join("package").join("nodes.c"))
        .arg("-o")
        .arg(&program)
        .status()?;
    let fault = if !compiled.success() {
        "did not compile the C program that shows the fault"
    } else if Command::new(&program).status()?.code() == Some(1) {
        "compiles recursive functions correctly"
    } else {
        "has the fault with recursive functions"
    };
    Ok(format!("{version} {fault}"))
}

/// Each recursive function gives the answer for the tree as it is when called. The line about
/// `clang` is written past the test harness, which would hide it in a run that passes.
#[test]
fn recursive_functions_see_each_change_in_a_release_build() {
    let clang = describe_clang().unwrap();
    writeln!(io::stderr(), "issue #2319: {clang}").unwrap();
    build_runtime();
    let directory = package("recursion-release", &[("main.byn", PROGRAM)]).unwrap();
    let ran = Command::new(BARYON)
        .args(["run", "--release"])
        .arg(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        EXPECTED,
        "built with {clang}\n{}",
        stderr(&ran)
    );
}
