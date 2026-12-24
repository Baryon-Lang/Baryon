//! What a debug build prints when an error reaches the end of `main`: the calls it left, down to
//! the `raise`, before the line that names it, as Python's traceback ends (roadmap 0.8.37).

use super::{BACKTRACE, BARYON, baryon_build, package, stderr};
use std::path::Path;
use std::process::Command;

/// Ways for an error to reach the end of `main`, one for each word the program is given.
const PROGRAM: &str = "\
import sys


class TooHot(Exception):
    degrees: float


def read(text: str) -> Raises[float, TooHot | ValueError]:
    value = float(text)
    if value > 100.0:
        raise TooHot(value)
    return value


def night(text: str) -> Raises[float, TooHot | ValueError]:
    return read(text) + 1.0


def close() -> Raises[None, ValueError]:
    raise ValueError(\"closing\")


def again(name: str) -> Raises[None, TooHot | ValueError]:
    try:
        print(night(\"x\"))
    except ValueError as error:
        try:
            close()
        except ValueError:
            print(\"closed\")
        for turn in range(300):
            try:
                close()
            except ValueError:
                pass
        if name == \"bare\":
            raise
        raise error


def new() -> Raises[None, TooHot | ValueError]:
    try:
        print(night(\"x\"))
    except ValueError:
        raise TooHot(3.0)


def cleaned() -> Raises[None, OSError | ValueError]:
    try:
        with open(sys.argv[0]) as file:
            close()
    finally:
        try:
            close()
        except ValueError:
            print(\"cleaned\")


def down(n: int) -> Raises[int, ValueError]:
    if n == 0:
        raise ValueError(\"bottom\")
    return down(n - 1) + 1


def parallel() -> Raises[None, ValueError]:
    seen = Array.zeros(1000)
    for i in prange(1000):
        try:
            close()
        except ValueError:
            seen[i] = 1.0
    if seen.sum() == 1000.0:
        close()


def main() -> Raises[None, TooHot | OSError | ValueError]:
    way = sys.argv[1].copy()
    if way == \"own\":
        print(night(\"300\"))
    elif way == \"library\":
        print(night(\"warm\"))
    elif way == \"bare\" or way == \"named\":
        again(way)
    elif way == \"new\":
        new()
    elif way == \"cleaned\":
        cleaned()
    elif way == \"deep\":
        print(down(1000))
    elif way == \"parallel\":
        parallel()
    else:
        print(open(\"no such file\").read())
";

/// What standard error says when `program` ends with an error for `way`, each file named without
/// the folder it is in.
fn report(program: &Path, directory: &Path, way: &str) -> std::io::Result<String> {
    let ran = Command::new(program).arg(way).output()?;
    assert_eq!(ran.status.code(), Some(1), "{way}: {}", stderr(&ran));
    let folder = std::fs::canonicalize(directory.join("package"))?;
    let text = stderr(&ran).replace(&format!("{}/", folder.display()), "");
    let folder = directory.join("package");
    Ok(text.replace(&format!("{}/", folder.display()), ""))
}

/// Each call the error left is listed, most recent last, down to where it was first raised.
#[test]
fn an_error_nobody_catches_names_its_calls() {
    let directory = package("error_calls", &[("main.byn", PROGRAM)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let bad = "error: ValueError: could not convert string to float: ";
    for (way, calls, error) in [
        (
            "own",
            "main.main at main.byn:79:15|main.night at main.byn:16:12|main.read at main.byn:11:9",
            "error: TooHot(degrees=300.0)",
        ),
        (
            "library",
            "main.main at main.byn:81:15|main.night at main.byn:16:12|main.read at main.byn:9:13",
            &format!("{bad}'warm'"),
        ),
        // Raised again after 301 other errors, more than are remembered: where it was raised
        // first is kept all the same.
        (
            "bare",
            "main.main at main.byn:83:9|main.again at main.byn:37:13|[1 call left out]|\
             main.read at main.byn:9:13",
            &format!("{bad}'x'"),
        ),
        (
            "named",
            "main.main at main.byn:83:9|main.again at main.byn:38:9|[1 call left out]|\
             main.read at main.byn:9:13",
            &format!("{bad}'x'"),
        ),
        (
            "new",
            "main.main at main.byn:85:9|main.new at main.byn:45:9",
            "error: TooHot(degrees=3.0)",
        ),
        (
            "cleaned",
            "main.main at main.byn:87:9|main.cleaned at main.byn:51:13|main.close at main.byn:20:5",
            "error: ValueError: closing",
        ),
        (
            "deep",
            "main.main at main.byn:89:15|main.down at main.byn:62:12|main.down at main.byn:62:12|\
             main.down at main.byn:62:12|[previous line repeated 252 more times]|\
             [745 calls left out]|main.down at main.byn:61:9",
            "error: ValueError: bottom",
        ),
        (
            "parallel",
            "main.main at main.byn:91:9|main.parallel at main.byn:73:9|main.close at main.byn:20:5",
            "error: ValueError: closing",
        ),
        (
            "file",
            "main.main at main.byn:93:15",
            "error: OSError: [Errno 2] No such file or directory: 'no such file'",
        ),
    ] {
        let calls = calls.replace('|', "\n  ");
        assert_eq!(
            report(&program, &directory, way).unwrap(),
            format!("{BACKTRACE}  {calls}\n{error}\n"),
            "{way}"
        );
    }
}

/// A release build notes nothing and prints the error alone.
#[test]
fn a_release_build_prints_the_error_alone() {
    let directory = package("error_calls_release", &[("main.byn", PROGRAM)]).unwrap();
    let program = directory.join("program");
    let built = Command::new(BARYON)
        .args(["build", "--release"])
        .arg(directory.join("package"))
        .arg(&program)
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    assert_eq!(
        report(&program, &directory, "own").unwrap(),
        "error: TooHot(degrees=300.0)\n"
    );
}

/// Errors that do not leave the function straight from their `raise`: something else runs first,
/// or the function raises the same type in two places, which share the code they end with.
const PUT_ASIDE: &str = "\
import sys


class Door(Struct):
    name: str

    def __enter__(self: Owned[Self]) -> Self:
        return self

    def __exit__(self) -> None:
        print(\"shut\")


class Loud(Struct):
    name: str

    def __del__(self: InOut[Self]) -> None:
        try:
            low(0)
        except ValueError:
            print(\"dropped\")


def low(n: int) -> Raises[None, ValueError]:
    if n == 0:
        raise ValueError(\"zero\")
    if n == 1:
        raise ValueError(\"one\")


def after(n: int) -> Raises[None, ValueError]:
    try:
        low(2)
        if n == 5:
            raise ValueError(\"after\")
    finally:
        print(\"done\")


def inside(n: int) -> Raises[None, ValueError]:
    with Door(\"front\") as door:
        low(2)
        if n == 5:
            raise ValueError(\"inside\")


def caught(n: int) -> Raises[None, ValueError]:
    try:
        low(2)
        if n == 5:
            raise ValueError(\"caught\")
    except ValueError:
        print(\"again\")
        raise


def dropped() -> Raises[None, ValueError]:
    loud = Loud(\"bell\")
    low(1)
    print(loud.name)


def made() -> Raises[None, ValueError]:
    error = ValueError(\"made\")
    print(\"made\")
    raise error


def main() -> Raises[None, ValueError]:
    way = sys.argv[1].copy()
    if way == \"first\":
        low(0)
    elif way == \"second\":
        low(1)
    elif way == \"after\":
        after(5)
    elif way == \"inside\":
        inside(5)
    elif way == \"caught\":
        caught(5)
    elif way == \"dropped\":
        dropped()
    else:
        made()
";

/// The last call is the `raise` itself, not the function's first line, its first call or the
/// bare `raise` that sent the error on, and an error a `__del__` catches on the way takes none of
/// the calls with it.
#[test]
fn an_error_put_aside_names_its_own_raise() {
    let directory = package("error_calls_aside", &[("main.byn", PUT_ASIDE)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    for (way, calls, message) in [
        ("first", "main.low at main.byn:26:9", "zero"),
        ("second", "main.low at main.byn:28:9", "one"),
        ("after", "main.after at main.byn:35:13", "after"),
        ("inside", "main.inside at main.byn:44:13", "inside"),
        ("caught", "main.caught at main.byn:51:13", "caught"),
        (
            "dropped",
            "main.dropped at main.byn:59:5\n  main.low at main.byn:28:9",
            "one",
        ),
        ("made", "main.made at main.byn:66:5", "made"),
    ] {
        let report = report(&program, &directory, way).unwrap();
        let (_, below_main) = report.split_once("main.main at main.byn:").unwrap();
        let (_, below_main) = below_main.split_once('\n').unwrap();
        assert_eq!(
            below_main,
            format!("  {calls}\nerror: ValueError: {message}\n"),
            "{way}"
        );
    }
}
