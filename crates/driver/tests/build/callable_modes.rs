//! Functions passed as a `Callable` whose parameters are `InOut` or `Owned` (decision 0077,
//! issue #827), built and run: each argument goes by its mode, as in a direct call. Before,
//! every argument went as a read-only borrow, so `eat` freed a string its caller still held
//! and `grow` changed a list through a read-only pointer.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// A function with an `InOut` parameter through a `Callable` parameter and a local, one with an
/// `Owned` parameter through both, and an `InOut` array view through a local, whose change
/// reaches the array.
const MODES: &str = r#"
def ms(n: i64) -> str:
    s = ""
    for i in range(n):
        s += "ab"
    return s


def eat(s: Owned[str]) -> i64:
    return len(s)


def grow(a: InOut[list[i64]]) -> i64:
    a.append(7)
    return len(a)


def scale(a: InOut[Array[f64, 1]], k: f64) -> f64:
    a *= k
    return a[0]


def change(f: Callable[[InOut[list[i64]]], i64], xs: InOut[list[i64]]) -> i64:
    return f(xs)


def give(f: Callable[[Owned[str]], i64], s: Owned[str]) -> i64:
    return f(s)


def main():
    ys = [1, 2]
    print(change(grow, ys))
    print(ys)
    k = grow
    print(k(ys))
    print(ys)
    h = eat
    s = ms(3)
    print(h(s))
    print(give(eat, ms(2)))
    t = ms(4)
    print(give(h, t))
    a = Array([1.0, 2.0, 3.0, 4.0])
    m = scale
    print(m(a[1:3], 10.0))
    print(a)
"#;

/// Valgrind set to fail on an error or a lost block, when it can run here.
fn valgrind() -> Option<Command> {
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    there.then(|| {
        let mut command = Command::new("valgrind");
        command.args([
            "--quiet",
            "--error-exitcode=99",
            "--leak-check=full",
            "--errors-for-leak-kinds=definite",
            "--show-leak-kinds=definite",
        ]);
        command
    })
}

/// Each call changes, moves or borrows as its `Callable` says, under Valgrind where there is
/// one: no invalid free, no read of freed memory and no leak.
#[test]
fn arguments_go_by_the_mode_a_callable_writes() {
    let directory = package("callable_modes", &[("main.byn", MODES)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = match valgrind() {
        Some(mut valgrind) => valgrind.arg(&executable).output(),
        None => Command::new(&executable).output(),
    }
    .unwrap();
    assert_eq!(stderr(&ran), "");
    assert!(ran.status.success());
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "3\n[1, 2, 7]\n4\n[1, 2, 7, 7]\n6\n4\n8\n20.0\n[ 1. 20. 30.  4.]\n"
    );
}
