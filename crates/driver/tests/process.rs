//! Checking `sys` and `os` (decision 0036), end to end: programs go through the parser, the
//! syntax check, the resolver and the checker, and the rendered diagnostics are compared in
//! full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// `sys.argv` is a `list[str]`, `sys.exit` takes one `int`, `os.getenv` and `os.environ.get`
/// take a `str` name and an optional `str` default, and a member decision 0036 has but this
/// slice does not build is reported by name (decision 0036).
#[test]
fn sys_and_os_are_checked() {
    let program = r#"
import os
import sys


def f() -> str:
    args: list[str] = sys.argv
    n: int = sys.argv
    sys.exit([1])
    sys.exit(1, 2)
    home: str | None = os.getenv("HOME")
    threads: str = os.environ.get("OMP_NUM_THREADS", "1")
    bad: str = os.getenv("HOME")
    os.getenv(3)
    line = sys.path
    os.environ.setdefault("A", "B")
    return threads
"#;
    assert_eq!(
        check_one(program),
        r#"error: expected `i64`, found `list[str]`
 --> main.byn:7:14
  |
7 |     n: int = sys.argv
  |              ^^^^^^^^ the annotation says `i64`

error: expected `i64`, found `list[i64]`
 --> main.byn:8:14
  |
8 |     sys.exit([1])
  |              ^^^ an exit status is `i64`

error: `sys.exit` takes one status
 --> main.byn:9:5
  |
9 |     sys.exit(1, 2)
  |     ^^^^^^^^^^^^^^ wrong arguments
  = note: for example `sys.exit(2)`, an `int` from 0 to 255, or `sys.exit("no such file")`

error: this value may be `None`
  --> main.byn:12:16
   |
12 |     bad: str = os.getenv("HOME")
   |                ^^^^^^^^^^^^^^^^^ has type `str | None`
   = note: give it a name and check it first: `if value is not None:`

error: expected `str`, found `i64`
  --> main.byn:13:15
   |
13 |     os.getenv(3)
   |               ^ a variable's name and default are `str`

error: `sys.path` is not in Baryon yet
  --> main.byn:14:16
   |
14 |     line = sys.path
   |                ^^^^ not built
   = note: so far `sys` has `argv`, `exit`, `stdin`, `stdout`, `stderr`, `platform`, `maxsize` and `byteorder`, and `os` has `environ`, `getenv`, `listdir`, `walk`, `remove`, `rename`, `mkdir`, `makedirs`, `rmdir`, `getcwd`, `getpid`, `cpu_count`, `name`, `sep`, `linesep`, `path` and `ErrorKind` (decision 0036)

error: `os.environ.setdefault` is not in Baryon yet
  --> main.byn:15:5
   |
15 |     os.environ.setdefault("A", "B")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built
   = note: so far `sys` has `argv`, `exit`, `stdin`, `stdout`, `stderr`, `platform`, `maxsize` and `byteorder`, and `os` has `environ`, `getenv`, `listdir`, `walk`, `remove`, `rename`, `mkdir`, `makedirs`, `rmdir`, `getcwd`, `getpid`, `cpu_count`, `name`, `sep`, `linesep`, `path` and `ErrorKind` (decision 0036)"#
    );
}

/// `os.environ[name]`, `name in os.environ` and `os.environ.copy()` read the environment;
/// anything that would change it is a compile error, and so is `os.environ` on its own, which has
/// no type (decision 0036, part 5).
#[test]
fn the_environment_is_read_four_ways_and_never_changed() {
    let program = r#"
import os


def f(name: str) -> str:
    home = os.environ["HOME"]
    env: dict[str, str] = os.environ.copy()
    if name in os.environ and "CI" not in os.environ:
        return os.environ[name]
    os.environ["A"] = "b"
    del os.environ["A"]
    os.putenv("A", "b")
    os.unsetenv("A")
    table = os.environ
    count: int = os.environ[3]
    found: bool = 3 in os.environ
    os.environ.copy(1)
    return home
"#;
    assert_eq!(
        check_one(program),
        r#"error: the environment is read-only
 --> main.byn:9:5
  |
9 |     os.environ["A"] = "b"
  |     ^^^^^^^^^^^^^^^ cannot be changed
  = note: changing it would race with every thread that reads it; to run a program with another environment, pass it one: `subprocess.run(..., env=...)` (decision 0036)

error: the environment is read-only
  --> main.byn:10:9
   |
10 |     del os.environ["A"]
   |         ^^^^^^^^^^^^^^^ cannot be changed
   = note: changing it would race with every thread that reads it; to run a program with another environment, pass it one: `subprocess.run(..., env=...)` (decision 0036)

error: the environment is read-only
  --> main.byn:11:5
   |
11 |     os.putenv("A", "b")
   |     ^^^^^^^^^^^^^^^^^^^ cannot be changed
   = note: changing it would race with every thread that reads it; to run a program with another environment, pass it one: `subprocess.run(..., env=...)` (decision 0036)

error: the environment is read-only
  --> main.byn:12:5
   |
12 |     os.unsetenv("A")
   |     ^^^^^^^^^^^^^^^^ cannot be changed
   = note: changing it would race with every thread that reads it; to run a program with another environment, pass it one: `subprocess.run(..., env=...)` (decision 0036)

error: `os.environ` is not a value on its own
  --> main.byn:13:16
   |
13 |     table = os.environ
   |                ^^^^^^^ read one variable, or copy them all
   = note: the environment is read with `os.environ[name]`, `os.environ.get(name)`, `name in os.environ` and `os.environ.copy()`, which gives a `dict[str, str]` (decision 0036)

error: expected `str`, found `i64`
  --> main.byn:14:29
   |
14 |     count: int = os.environ[3]
   |                             ^ a variable's name is `str`

error: expected `i64`, found `str`
  --> main.byn:14:18
   |
14 |     count: int = os.environ[3]
   |                  ^^^^^^^^^^^^^ the annotation says `i64`

error: expected `str`, found `i64`
  --> main.byn:15:19
   |
15 |     found: bool = 3 in os.environ
   |                   ^ a variable's name is `str`

error: `copy` takes no arguments
  --> main.byn:16:5
   |
16 |     os.environ.copy(1)
   |     ^^^^^^^^^^^^^^^^^^ wrong arguments"#
    );
}

/// `OSError` and `os.ErrorKind` are classes of the standard library's own source (decision
/// 0038): their fields and members are checked like a program's, and a name the class does not
/// have is an error.
#[test]
fn os_error_and_error_kind_are_library_classes() {
    let program = r#"
import os
from os import ErrorKind


def describe(error: OSError) -> str:
    if error.kind == ErrorKind.FILE_NOT_FOUND:
        return "no " + error.filename
    code: i32 = error.errno
    return error.message


def fail() -> Raises[None, OSError]:
    raise OSError(os.ErrorKind.PERMISSION, 13, "Permission denied", "data.txt")
"#;
    assert_eq!(
        check_one(program),
        r"error: `OSError` has no field or method `message`
 --> main.byn:9:12
  |
9 |     return error.message
  |            ^^^^^^^^^^^^^ not defined on this struct"
    );
}

/// A call of a member a standard module does not have is reported at the call, as `os` and `sys`
/// report theirs (roadmap 1.9.52): a function of `math`, and one of a module written in Baryon.
/// A name imported from a module is reported at its import (roadmap 1.7.147). Before, each passed
/// the checker with an unknown type and the build stopped on "the compiler cannot handle this call
/// yet".
#[test]
fn missing_members_of_standard_modules_are_reported() {
    let program = r"
import math
import special
from linalg import cond


def use_them(x: f64) -> f64:
    return math.nothing(x) + cond(x) + special.nothing(x)
";
    assert_eq!(
        check_one(program),
        "\
error: `linalg.cond` is not in Baryon yet
 --> main.byn:3:20
  |
3 | from linalg import cond
  |                    ^^^^ not defined there
  = note: the language reference lists what `linalg` has; the roadmap's Ideas table is the \
place to ask for more

error: `math.nothing` is not in Baryon yet
 --> main.byn:7:12
  |
7 |     return math.nothing(x) + cond(x) + special.nothing(x)
  |            ^^^^^^^^^^^^^^^ not built
  = note: the language reference lists what `math` has; the roadmap's Ideas table is the place \
to ask for more

error: `special.nothing` is not in Baryon yet
 --> main.byn:7:40
  |
7 |     return math.nothing(x) + cond(x) + special.nothing(x)
  |                                        ^^^^^^^^^^^^^^^^^^ not built
  = note: the language reference lists what `special` has; the roadmap's Ideas table is the \
place to ask for more"
    );
}

/// A standard module's member read as a value or written as a type is reported where it is
/// written (roadmap 1.9.56), where before each was an unknown type the build stopped on: only
/// a constant such as `math.pi` is read without a call, and only `random.Philox` names a type,
/// so a generator can be an `InOut` parameter.
#[test]
fn standard_members_are_values_and_types_only_where_baryon_has_them() {
    let program = r"
import math
import random
import zlib
from random import Philox


def draw(g: InOut[Philox], h: InOut[random.Philox]) -> f64:
    return g.uniform() + h.uniform() + math.pi


def misuse(x: zlib.Thing, m: random) -> f64:
    f = math.fsum
    try:
        return zlib.nothing
    except zlib.error:
        return 0.0
";
    assert_eq!(
        check_one(program),
        "\
error: `zlib.Thing` is not a type in Baryon
  --> main.byn:11:15
   |
11 | def misuse(x: zlib.Thing, m: random) -> f64:
   |               ^^^^^^^^^^ not a type
   = note: the language reference lists the types `zlib` has

error: `random` is a module, not a type
  --> main.byn:11:30
   |
11 | def misuse(x: zlib.Thing, m: random) -> f64:
   |                              ^^^^^^ expected a type

error: `math.fsum` is not a value in Baryon
  --> main.byn:12:14
   |
12 |     f = math.fsum
   |              ^^^^ not a constant
   = note: only a module's constants, such as `math.pi`, and most functions of `math` are read \
without a call; the language reference lists what `math` has

error: `zlib.error` is not a type in Baryon
  --> main.byn:15:12
   |
15 |     except zlib.error:
   |            ^^^^^^^^^^ not a type
   = note: the language reference lists the types `zlib` has

error: `zlib.nothing` is not a value in Baryon
  --> main.byn:14:21
   |
14 |         return zlib.nothing
   |                     ^^^^^^^ not a constant
   = note: only a module's constants, such as `math.pi`, and most functions of `math` are read \
without a call; the language reference lists what `zlib` has"
    );
}

/// `os.getenv(name, default)` gives `default` back when the variable is not set, so the default
/// moves into the call, as `dict.get`'s does (roadmap 1.9.1144, Neon's issue #1562). The
/// checker let the program read it after, and both `v` and `s` freed one text.
#[test]
fn a_default_moves_into_getenv() {
    let program = r#"import os


def main():
    s = f"fallback{1}"
    v = os.getenv("NAME", s)
    print(v, s)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `s` was moved
 --> main.byn:7:14
  |
7 |     print(v, s)
  |              ^ read after the move
 ::: main.byn:6:27
  |
6 |     v = os.getenv(\"NAME\", s)
  |                           - `s` moved here
  = note: a value has one owner, so once it is moved `s` no longer holds it; to keep both, move a copy: `v = os.getenv(\"NAME\", s.copy())`"
    );
}
