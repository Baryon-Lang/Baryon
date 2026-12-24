//! A file `with open(...) as out:` opened is closed on every way out of its block (roadmap
//! 1.9.369, issue #1115, found by the pre-tag re-scan as S34): the end of the body, `break`,
//! `continue`, `return` and an error caught in the same function, as a context manager's
//! `__exit__` is called. It was closed only where the body fell through, so a file left by
//! `break` or a caught error read back empty until the function ended.

use super::{BARYON, build_runtime, package, stderr};
use std::io;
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

/// Builds `program` as the package `name` in a debug and a release build, runs each on a file of
/// its own, under Valgrind where it can run, and compares what it prints with `expected`.
fn prints_in_both(name: &str, program: &str, expected: &str) -> io::Result<()> {
    build_runtime();
    let directory = package(name, &[("main.byn", program)])?;
    for (mode, name) in [(&[][..], "debug"), (&["--release"][..], "release")] {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        let file = directory.join(format!("{name}.txt"));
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

/// Each file reads back what was written before its block was left, in a debug and a release
/// build, with no invalid read and no leak, as Python prints.
#[test]
fn a_with_file_is_closed_on_every_way_out() -> io::Result<()> {
    prints_in_both(
        "with_file_exits",
        EXITS,
        "break0\ncontinue0\nstopped at 2\nerror0\n1 returned1\n",
    )
}

/// `with` over several files, and over files and context managers together (roadmap 1.7.131).
const SEVERAL: &str = r##"
import os
import sys


class Gate(Struct):
    name: str

    def __enter__(self: Owned[Self]) -> Self:
        print("in", self.name)
        return self

    def __exit__(self):
        print("out", self.name)


def copied(source: str, target: str) -> Raises[int, OSError]:
    with open(source) as old, open(target, "w") as new:
        count = 0
        for line in old:
            if line.startswith("#"):
                continue
            if line.startswith("end"):
                return count
            new.write(line.upper())
            count += 1
    return -count


def opened() -> Raises[int, OSError]:
    return len(os.listdir("/proc/self/fd")) if os.path.exists("/proc/self/fd") else 0


def run(path: str) -> Raises[None, OSError]:
    other = path + ".copy"
    with open(path, "w") as out, open(other, "w") as empty:
        out.write("# x\none\ntwo\n")
    print(copied(path, other), open(other).read().split())
    with open(path, "a") as out:
        out.write("end\nthree\n")
    print(copied(path, other), open(other).read().split())
    with Gate("a"), open(path) as first, Gate("b") as gate, open(other) as second:
        print(gate.name, first.readline().strip(), second.read().split())
    third = path + ".names"
    with open(third, "w") as names, Gate("d"):
        names.write(path + "\n")
    with open(third) as names, open(names.readline().strip()) as first, Gate(first.readline()):
        print(first.readline().strip(), names.read() == "")
    before = opened()
    for attempt in range(3):
        try:
            with Gate("c"), open(path) as first, open(path + ".none") as second:
                print("never", second.read())
        except OSError:
            print("not there")
        with open(path) as first, open(other) as second:
            if attempt == 1:
                continue
            if attempt == 2:
                break
            print(first.readline().strip(), second.readline().strip())
    print(opened() - before)


def main() -> None:
    try:
        run(sys.argv[1])
    except OSError as error:
        print("os error")
"##;

/// Every file of one `with` is open in its block and closed on every way out of it, the last
/// first, also when a later one cannot be opened. A later item may read an earlier one (roadmap
/// 1.7.134).
#[test]
fn a_with_statement_opens_several_files() -> io::Result<()> {
    prints_in_both(
        "with_several_files",
        SEVERAL,
        "-2 ['ONE', 'TWO']\n2 ['ONE', 'TWO']\nin a\nin b\nb # x ['ONE', 'TWO']\nout b\nout a\n\
         in d\nout d\nin # x\n\none True\nout # x\n\n\
         in c\nout c\nnot there\n# x ONE\nin c\nout c\nnot there\nin c\nout c\nnot there\n0\n",
    )
}
