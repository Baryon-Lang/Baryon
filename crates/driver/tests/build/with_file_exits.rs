//! A file `with open(...) as out:` opened is closed on every way out of its block (roadmap
//! 1.9.369, issue #1115, found by the pre-tag re-scan as S34): the end of the body, `break`,
//! `continue`, `return` and an error caught in the same function, as a context manager's
//! `__exit__` is called. It was closed only where the body fell through, so a file left by
//! `break` or a caught error read back empty until the function ended.

use super::{BARYON, build_runtime, package, stderr};
use std::process::Command;

/// Each way out of a `with` block that writes a file, each followed by reading the file back.
const EXITS: &str = r#"
import sys


class Stopped(Exception):
    what: str


def measure(k: i64) -> Raises[i64, Stopped]:
    if k > 1:
        raise Stopped(f"stopped at {k}")
    return k


def back(path: str) -> Raises[str, OSError]:
    with open(path) as f:
        return f.read().strip()


def written(path: str) -> Raises[i64, OSError]:
    with open(path, "w") as out:
        out.write(f"returned{1}\n")
        return 1


def run(path: str) -> Raises[None, OSError]:
    for attempt in range(2):
        with open(path, "w") as out:
            out.write(f"break{attempt}\n")
            break
    print(back(path))
    for attempt in range(1):
        with open(path, "w") as out:
            out.write(f"continue{attempt}\n")
            continue
    print(back(path))
    try:
        with open(path, "w") as out:
            out.write(f"error{0}\n")
            print(measure(2))
    except Stopped as error:
        print(error.what)
    print(back(path))
    print(written(path), back(path))


def main() -> None:
    try:
        run(sys.argv[1])
    except OSError as error:
        print("os error")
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

/// Each file reads back what was written before its block was left, in a debug and a release
/// build, with no invalid read and no leak, as Python prints.
#[test]
fn a_with_file_is_closed_on_every_way_out() {
    build_runtime();
    let directory = package("with_file_exits", &[("main.byn", EXITS)]).unwrap();
    for (mode, name) in [(&[][..], "debug"), (&["--release"][..], "release")] {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let file = directory.join(format!("{name}.txt"));
        let ran = match valgrind() {
            Some(mut valgrind) => valgrind.arg(&executable).arg(&file).output(),
            None => Command::new(&executable).arg(&file).output(),
        }
        .unwrap();
        assert_eq!(stderr(&ran), "", "{name}");
        assert!(ran.status.success(), "{name}");
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "break0\ncontinue0\nstopped at 2\nerror0\n1 returned1\n",
            "{name}"
        );
    }
}
