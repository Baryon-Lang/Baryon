//! Loop variables that hold their own value, a `range` count or a file's line, bound to a
//! variable of a wider type, built and run under Valgrind (roadmap 1.9.390, issue #1140, found
//! by the pre-tag data re-scan as R34). `n: i64 | None` then `for n in range(3):` passed
//! `check` and stopped at `build`: the counter took the wider type, and a line moved into a
//! `str | None` variable as a `str`. Each pass now converts the value to the variable's type.
//! A `with` target of a wider type is built and run the same way (roadmap 1.7.31).

use super::{BARYON, build_runtime, package, stderr};
use std::io;
use std::process::Command;

/// Each loop form, every value read by a function that takes the wider type. The program
/// writes, then reads, the file named by its first argument.
const COUNTERS: &str = r#"
import sys


def d(n: i64 | None) -> str:
    if n is None:
        return "none"
    return f"n {n}"


def ds(s: str | None) -> str:
    if s is None:
        return "none"
    return s.strip() + "!"


def main() -> Raises[None, OSError]:
    n: i64 | None = None
    print(d(n))
    for n in range(2):
        print(d(n))
    for n in reversed(range(2)):
        print(d(n))
    step = 2
    for n in range(0, 5, step):
        print(d(n))
    print(d(n))
    with open(sys.argv[1], "w") as out:
        out.write(f"first line long enough to live on the heap {1}\nsecond\n")
    line: str | None = None
    print(ds(line))
    with open(sys.argv[1]) as f:
        for line in f:
            print(ds(line))
    print(ds(line))
"#;

/// What Python prints for [`COUNTERS`].
const EXPECTED: &str = "none\nn 0\nn 1\nn 1\nn 0\nn 0\nn 2\nn 4\nn 4\nnone\n\
first line long enough to live on the heap 1!\nsecond!\nsecond!\n";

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

/// Each count and line reads as the wider type, in a debug and a release build, with no
/// invalid read and no leak, and prints what Python prints.
#[test]
fn a_counter_or_a_line_converts_to_a_wider_variable() -> io::Result<()> {
    prints_cleanly("wider_counters", COUNTERS, EXPECTED)
}

/// `with ... as g:` with `g` declared wider, as a `T | None` or a union, for a context manager
/// whose `__exit__` takes it each way and for a file (roadmap 1.7.31): the block's end finds the
/// value inside the variable, on every way out.
#[test]
fn a_with_target_may_be_a_wider_variable() -> io::Result<()> {
    prints_cleanly(
        "wider_with_targets",
        include_str!("../fixtures/with_targets/wider.byn"),
        include_str!("../fixtures/with_targets/wider.txt"),
    )
}

/// Builds `program`, debug and release, runs it under Valgrind with the path of a file it may
/// write, and checks that it prints `expected` with no invalid read and no leak.
pub(super) fn prints_cleanly(name: &str, program: &str, expected: &str) -> io::Result<()> {
    build_runtime();
    let directory = package(name, &[("main.byn", program)])?;
    let file = directory.join("lines.txt");
    for (mode, name) in [(&[][..], "debug"), (&["--release"][..], "release")] {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = match valgrind() {
            Some(mut valgrind) => valgrind.arg(&executable).arg(&file).output(),
            None => Command::new(&executable).arg(&file).output(),
        }?;
        assert_eq!(stderr(&ran), "", "{name}");
        assert!(ran.status.success(), "{name}");
        assert_eq!(String::from_utf8_lossy(&ran.stdout), expected, "{name}");
    }
    Ok(())
}
