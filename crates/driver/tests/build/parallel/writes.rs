//! Writes inside parallel loops, built and run (roadmap 1.9.859, 1.9.990, 1.9.457, 1.9.1055 and
//! 1.9.1038): a `case` capture is private to its iteration even when a variable of its name was
//! assigned before the loop on one path, an `InOut` parameter of a `Callable` writes the element
//! it is passed, an accumulated field promoted from an embedded struct gets a private copy per
//! thread, a loop variable or capture that borrows its value is read in place, and a tuple
//! target writes each array it names. Each program prints what it would print with the loop run
//! in order.

use crate::{baryon_build, package, panic_report, program_command, stderr};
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

/// A `prange` body reads a `for` loop variable or a `case` capture that borrows its value from
/// the place it borrows (roadmap 1.9.1055, Neon's issue #1455): lowering passed the body the
/// local of the same name instead, which held an array moved away before the loop, or nothing
/// at all, so the body read freed or unset memory. Valgrind, where it runs, fails the test on
/// any invalid read.
#[test]
fn a_borrowing_loop_variable_or_capture_is_read_in_place() {
    let program = "\
class Box(Struct):
    arr: Array[f64, 1]


def take(x: Owned[Array[f64, 1]]):
    print(x)


def loop_variable():
    a = Array([9.0, 8.0])
    take(a)
    xs = [Array([1.0, 2.0])]
    out = Array.zeros(2)
    for a in xs:
        for i in prange(2):
            out[i] = a[i]
    print(out)


def capture(b: Box):
    out = Array.zeros(2)
    match b:
        case Box(a):
            for i in prange(2):
                out[i] = a[i]
    print(out)


def main():
    loop_variable()
    capture(Box(Array([3.0, 4.0])))
";
    let directory = package("borrowed-in-a-parallel-loop", &[("main.byn", program)]).unwrap();
    let (output, built) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let valgrind = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if valgrind {
        Command::new("valgrind")
            .args(["--quiet", "--error-exitcode=99", "--leak-check=no"])
            .arg(&built)
            .output()
    } else {
        program_command(&built).output()
    }
    .unwrap();
    assert_eq!((ran.status.code(), stderr(&ran).as_str()), (Some(0), ""));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[9. 8.]\n[1. 2.]\n[3. 4.]\n"
    );
}

/// A tuple target in a `prange` body, `a[i], b[i] = ...`, writes each array it names at the
/// iteration's element (roadmap 1.9.1038, Neon's issue #1435): lowering looked only for a
/// variable at the target itself, found none in the tuple, and passed `a` and `b` to the body
/// as read-only copies, so every write was lost.
#[test]
fn a_tuple_target_writes_each_array_it_names() {
    let program = "\
Vec4 = Fixed[i64, (4,)]


def main():
    a = Vec4(0, 0, 0, 0)
    b = Vec4(0, 0, 0, 0)
    xs: Array[f64, 1] = Array.zeros(3)
    for i in prange(4):
        a[i], (b[i], c) = i + 10, (i + 20, 0)
    for i in prange(3):
        xs[i], d = 0.5 * i, i
    print(a[0], a[1], a[3], b[0], b[3], xs)
";
    let (printed, code, report) = run("tuple-target-in-a-parallel-loop", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(printed, "10 11 13 20 23 [0.  0.5 1. ]\n");
}

/// The body of a `prange` loop runs a whole chunk (roadmap 2.20), but for one with a loop in a loop,
/// such as a stencil's: that runs one iteration (roadmap 2.39), and the chunk function calls it
/// itself, with no function between them that keeps the shared arrays' addresses for the whole chunk,
/// since the body has other uses for the registers (roadmap 2.35).
#[test]
fn a_stencil_is_called_from_the_chunk_function() {
    let stencil = include_str!("../../../../../docs/examples/heat_equation.byn");
    let mut session = driver::Session::new();
    session.add_file("main.byn", stencil).unwrap();
    let module = session.compile(None, driver::Profile::Release).unwrap();
    let chunk = module
        .split("\ndefine ")
        .find(|function| function.contains("@main.step.chunk0("))
        .unwrap();
    let call = "call void @main.step.body0(i64 %iteration, ";
    assert_eq!(chunk.matches(call).count(), 1, "{chunk}");
    assert!(!module.contains("@main.step.loop0"), "{module}");
}

/// A `prange` body whose loops have a few steps each, such as those over the three coordinates of a
/// particle, runs a whole chunk, since the chunk's loop then saves a fifth of the time (roadmap
/// 2.39).
#[test]
fn a_body_of_short_loops_runs_a_whole_chunk() {
    let program = "\
def turned(r: Array[f64, 2], x: Array[f64, 2], y: InOut[Array[f64, 2]]) -> None:
    for i in prange(x.shape[0]):
        for j in range(3):
            for k in range(j, 3):
                y[i, j] += r[j, k] * x[i, k]


def main() -> None:
    y = Array.zeros((2, 3))
    turned(Array.ones((3, 3)), Array.ones((2, 3)), y)
    print(y)
";
    let mut session = driver::Session::new();
    session.add_file("main.byn", program).unwrap();
    let module = session.compile(None, driver::Profile::Release).unwrap();
    assert!(
        module.contains("call void @main.turned.body0(i64 %first, "),
        "{module}"
    );
}
