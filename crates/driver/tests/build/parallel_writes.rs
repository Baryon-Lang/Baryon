//! Writes inside parallel loops, built and run (roadmap 1.9.859 and 1.9.990): a `case` capture
//! is private to its iteration even when a variable of its name was assigned before the loop on
//! one path, and an `InOut` parameter of a `Callable` writes the element it is passed. Each
//! program prints what it would print with the loop run in order.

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

/// A `case` capture in a `prange` body binds a name for that iteration, even when a variable of
/// the name was assigned on one path before the loop (roadmap 1.9.859, Neon's issue #1312): the
/// iterations never share it, and the value from before the loop is dropped once.
#[test]
fn match_captures_in_a_parallel_loop_are_private() {
    let program = r#"class Cat(Struct):
    tag: str

    def __del__(self: InOut[Self]):
        print("drop cat:", self.tag)


class V(Struct, Copy):
    v: int


def run_union(flag: bool, a: int):
    if flag:
        w: V | Cat = Cat("owned_cat".copy())
    total = 0
    for i in prange(8):
        match V(i + a):
            case w:
                total += 1
    print(total)


def main():
    run_union(True, 0)
    run_union(False, 1)
"#;
    let (printed, status, report) =
        run("match-captures-in-a-parallel-loop-are-private", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
8
drop cat: owned_cat
8
"
    );
}

/// A `Callable` whose parameter is `InOut` writes the element it is passed, so a parallel loop
/// passing it each element of a `Fixed` array or a list keeps every write (roadmap 1.9.990,
/// Neon's issue #1240).
#[test]
fn an_in_out_callable_writes_in_a_parallel_loop() {
    let program = r"Vec4 = Fixed[i64, (4,)]


def bump(x: InOut[i64]):
    x += 10


def run_fixed(f: Callable[[InOut[i64]], None], xs: InOut[Vec4]):
    for i in prange(4):
        f(xs[i])


def run_list(f: Callable[[InOut[i64]], None], xs: InOut[list[i64]]):
    for i in prange(len(xs)):
        f(xs[i])


def main():
    a = Vec4(1, 2, 3, 4)
    run_fixed(bump, a)
    print(a[0], a[1], a[2], a[3])
    b = [5, 6, 7]
    run_list(bump, b)
    print(b)
";
    let (printed, status, report) =
        run("an-in-out-callable-writes-in-a-parallel-loop", program).unwrap();
    assert_eq!(report, "");
    assert_eq!(status, Some(0));
    assert_eq!(
        printed,
        "\
11 12 13 14
[15, 16, 17]
"
    );
}
