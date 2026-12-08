//! A read-only parameter of a `Copy` struct type that the function changes (roadmap 1.9.161).
//! The reference says a copy type is passed by value, so the function's changes are its own.
//! A `Copy` struct is passed by pointer, and the backend used to write the changes through the
//! caller's pointer: debug builds changed the caller's value, and release builds, where the
//! pointer is `noalias readonly`, read a loop's condition once. Now such a parameter is copied
//! in on entry.
use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Every way a body can change a read-only `Copy` parameter, in a debug and a release build:
/// the caller's values stay as they were and each function sees its own changes.
#[test]
fn a_changed_read_only_copy_parameter_is_the_functions_own() {
    build_runtime();
    let directory = package("changed-parameters", &[("main.byn", PROGRAM)]).unwrap();
    for mode in [&["run"][..], &["run", "--release"][..]] {
        let ran = Command::new(BARYON)
            .args(mode)
            .arg(directory.join("package"))
            .output()
            .unwrap();
        assert_eq!(stderr(&ran), "", "{mode:?}");
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "5 5 5\n12 2\n9 2\n7 2\n4 2\n30 3 4\n8 2\n2 1 2\n",
            "{mode:?}"
        );
    }
}

/// The program of [`a_changed_read_only_copy_parameter_is_the_functions_own`]. Each loop is
/// bounded, so a build that reads the condition once prints a wrong count instead of hanging.
const PROGRAM: &str = "\
class Pt(Struct, Copy):
    x: i64

    def drained(self) -> i64:
        self.x = 0
        return self.x + 4


class Pair(Struct, Copy):
    a: Pt
    b: Pt


def steps(p: Pt) -> i64:
    n = 0
    while p.x > 0 and n < 100:
        p.x -= 1
        n += 1
    return n


def add_ten(p: Pt) -> i64:
    p.x += 10
    return p.x


def replaced(p: Pt) -> i64:
    p = Pt(9)
    return p.x


def bump(q: InOut[Pt]):
    q.x += 5


def through_in_out(p: Pt) -> i64:
    bump(p)
    return p.x


def nested(pair: Pair) -> i64:
    pair.a.x = 10
    pair.b = Pt(20)
    return pair.a.x + pair.b.x


def in_tuple(t: tuple[Pt, i64]) -> i64:
    p = t[0]
    p.x += 6
    return p.x


def swapped(p: Pt, q: Pt) -> str:
    p, q = q, p
    return f\"{p.x} {q.x}\"


def main():
    p = Pt(5)
    print(steps(p), steps(p), p.x)
    q = Pt(2)
    print(add_ten(q), q.x)
    print(replaced(q), q.x)
    print(through_in_out(q), q.x)
    print(q.drained(), q.x)
    pair = Pair(Pt(3), Pt(4))
    print(nested(pair), pair.a.x, pair.b.x)
    print(in_tuple((q, 1)), q.x)
    print(swapped(Pt(1), q), q.x)
";
