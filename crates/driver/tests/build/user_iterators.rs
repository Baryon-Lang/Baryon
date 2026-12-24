//! `for` over the program's own classes (decision 0053) built and run: an iterator's
//! `__next__` is called once a pass until it raises `StopIteration`, on a temporary or on a
//! variable that keeps its state after the loop; an iterable's `__iter__` is called once; and
//! another error from `__next__` leaves the loop like any call's error. The ownership sweep's
//! `managers` sites run the same paths under Valgrind for every kind of value.

use super::examples::prints;
use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// `next(it)` on a variable and on a temporary, its `StopIteration` caught and passed on, and
/// comprehensions over iterators and iterables: with a condition, nested, of a dict, inside
/// another, and in a function that passes on the iterator's own error.
#[test]
fn next_and_comprehensions_take_an_iterators_values() {
    prints(
        "user-iterator-values",
        include_str!("../fixtures/user_iterators/values.byn"),
        include_str!("../fixtures/user_iterators/values.txt"),
    )
    .unwrap();
}

/// An iterator over a temporary and over a variable, a `break` and a second loop that goes on
/// where it stopped, a `return` from inside the loop, tuple targets and an error other than
/// `StopIteration`, an iterable whose `__iter__` copies its list, and the last value kept
/// after the loop.
const LOOPS: &str = "\
class Broken(Exception):
    at: int


class Countdown(Struct):
    left: int

    def __iter__(self: Owned[Self]) -> Self:
        return self

    def __next__(self: InOut[Self]) -> Raises[int, StopIteration]:
        if self.left == 0:
            raise StopIteration()
        self.left -= 1
        return self.left + 1


class Words(Struct):
    count: int
    fail_at: int

    def __next__(self: InOut[Self]) -> Raises[tuple[int, str], StopIteration | Broken]:
        if self.count == self.fail_at:
            raise Broken(self.count)
        if self.count == 0:
            raise StopIteration()
        self.count -= 1
        return (self.count, f\"w{self.count}\")


class Shelf(Struct):
    names: list[str]

    def __iter__(self) -> ShelfIterator:
        return ShelfIterator(self.names.copy(), 0)


class ShelfIterator(Struct):
    names: list[str]
    position: int

    def __next__(self: InOut[Self]) -> Raises[str, StopIteration]:
        if self.position == len(self.names):
            raise StopIteration()
        self.position += 1
        return self.names[self.position - 1].copy()


def words(n: int, fail_at: int) -> Raises[int, Broken]:
    total = 0
    for i, word in Words(n, fail_at):
        print(i, word)
        total += i
    return total


def first_big(limit: int) -> int:
    for n in Countdown(10):
        if n < limit:
            return n
    return -1


def main():
    for n in Countdown(3):
        print(n)
    c = Countdown(5)
    for n in c:
        if n == 3:
            break
    print(c.left)
    for n in c:
        print(\"again\", n)
    print(first_big(4))
    try:
        print(words(3, -1))
        print(words(4, 1))
    except Broken as error:
        print(f\"broken at {error.at}\")
    shelf = Shelf([\"a\", \"b\"])
    for name in shelf:
        print(name)
    for name in shelf:
        if name == \"b\":
            continue
        print(\"skip test\", name)
    last = \"\"
    for name in Shelf([\"x\", \"y\"]):
        last = name
    print(last, len(shelf.names))
";

/// Each loop goes over the values Python's would, in the same order.
#[test]
fn user_iterators_build_and_run() {
    prints(
        "user-iterators",
        LOOPS,
        "\
3
2
1
2
again 2
again 1
3
2 w2
1 w1
0 w0
3
3 w3
2 w2
1 w1
broken at 1
a
b
skip test a
y 2
",
    )
    .unwrap();
}

/// A loop target that can raise, `for xs[index()] in it:` or a tuple target holding one, drops
/// what `__next__` gave and the targets have not taken when its index raises (roadmap 1.9.855,
/// Neon's issue #1308): before, the string or the tuple's last two strings leaked on each
/// raised pass. A pass whose target does not raise moves each part into its target, freed once.
#[test]
fn a_raising_loop_target_drops_what_next_gave() {
    let program = "\
class Boom(Exception):
    pass


class Triples(Struct):
    left: int

    def __iter__(self: Owned[Self]) -> Triples:
        return self

    def __next__(self: InOut[Self]) -> Raises[tuple[str, str, str], StopIteration]:
        if self.left == 0:
            raise StopIteration()
        self.left -= 1
        return (f\"a{self.left}\", f\"mid{self.left}\", f\"tail{self.left}\")


class Words(Struct):
    left: int

    def __iter__(self: Owned[Self]) -> Words:
        return self

    def __next__(self: InOut[Self]) -> Raises[str, StopIteration]:
        if self.left == 0:
            raise StopIteration()
        self.left -= 1
        return f\"word{self.left}\"


def index(n: int) -> Raises[int, Boom]:
    if n > 5:
        raise Boom()
    return n


def main():
    xs = [f\"init{0}\", f\"init{1}\"]
    try:
        for a, xs[index(1)], c in Triples(left=2):
            print(a, xs[1], c)
        for xs[index(0)] in Words(left=2):
            print(xs[0])
    except Boom:
        print(\"not raised\")
    try:
        for xs[index(9)] in Words(left=1):
            pass
    except Boom:
        print(\"caught one\")
    try:
        for a, xs[index(9)], c in Triples(left=1):
            print(a, c)
    except Boom:
        print(\"caught three\")
    print(xs)
";
    build_runtime();
    let directory = package("user_iterator_raising_targets", &[("main.byn", program)]).unwrap();
    let valgrind = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    for mode in [&[][..], &["--release"][..]] {
        let executable = directory.join("program");
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = if valgrind {
            Command::new("valgrind")
                .args(["--quiet", "--error-exitcode=99", "--leak-check=full"])
                .args(["--errors-for-leak-kinds=definite"])
                .arg(&executable)
                .output()
                .unwrap()
        } else {
            Command::new(&executable).output().unwrap()
        };
        assert_eq!(stderr(&ran), "", "{mode:?}");
        assert_eq!(ran.status.code(), Some(0), "{mode:?}");
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "a1 mid1 tail1\na0 mid0 tail0\nword1\nword0\ncaught one\ncaught three\n\
             ['word0', 'mid0']\n",
            "{mode:?}"
        );
    }
}
