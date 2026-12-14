//! Writes inside parallel loops, built and run (roadmap 1.9.859, 1.9.990 and 1.9.457): a `case`
//! capture is private to its iteration even when a variable of its name was assigned before the
//! loop on one path, an `InOut` parameter of a `Callable` writes the element it is passed, and
//! an accumulated field promoted from an embedded struct gets a private copy per thread. Each
//! program prints what it would print with the loop run in order.

use crate::{baryon_build, package, panic_report, program_command, stderr};
use std::io;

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
    let ran = program_command(&program).output()?;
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

/// `accumulate=o.forces`, where `forces` is promoted from an embedded struct, gives each thread
/// its own copy of the field and sums them after the loop (roadmap 1.9.457, Neon's issue #1366):
/// lowering dropped the embedded step from the field's place, so the loop body missed the
/// copy and every thread wrote the shared array at once, losing updates. The nightly Helgrind
/// run checks it for races.
#[test]
fn an_accumulated_promoted_field_is_private_to_each_thread() {
    let program = "\
class Inner(Struct):
    forces: Array[f64, 1]


class Outer(Struct):
    pad: int
    inner: Embed[Inner]


def main():
    o = Outer(0, Inner(Array.zeros(8)))
    for i in prange(20000, accumulate=o.forces):
        o.forces[i % 8] += 1.0
    print(o.forces.sum(), o.forces[0])
";
    let (printed, code, report) = run("accumulated-promoted-field", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(printed, "20000.0 2500.0\n");
}
