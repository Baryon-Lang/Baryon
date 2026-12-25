//! Checking `pathlib.Path` and the directory functions of `os` (decision 0036, parts 1 and 7),
//! end to end: programs go through the parser, the syntax check, the resolver and the checker,
//! and the rendered diagnostics are compared in full.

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

/// A `Path` is made from one `str` or `Path`, joined with `/`, compared with `==`, copied, and
/// read through its parts and methods, the ones that touch the file system failing with `OSError`;
/// `open` takes one. A method Python's `Path` has and this one does not is reported with what it
/// has.
#[test]
fn paths_are_checked() {
    let program = r#"
from pathlib import Path


def good(root: Path, name: str) -> Raises[str, OSError]:
    out = Path("runs") / name / "out.csv"
    same: bool = out == root / "out.csv"
    kept: Path = out.copy()
    parts: str = out.name + out.stem + out.suffix + str(out.parent) + f"{kept}"
    if out.exists() and not out.is_dir() and out.is_file():
        written: int = out.write_text(parts, encoding="utf-8")
    entries: list[Path] = root.iterdir()
    with open(out) as f:
        return f.read() + out.read_text()


def bad(path: Path):
    Path(1)
    Path("a", b="b")
    path.chmod()
    path.exists(1)
    path.write_text()
"#;
    assert_eq!(
        check_one(program),
        r#"error: expected `str`, found `i64`
  --> main.byn:17:10
   |
17 |     Path(1)
   |          ^ a path is a `Path` or a `str`

error: `Path` takes paths alone
  --> main.byn:18:5
   |
18 |     Path("a", b="b")
   |     ^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `Path("runs", name, "out.csv")`

error: `Path` has no method `chmod`
  --> main.byn:19:5
   |
19 |     path.chmod()
   |     ^^^^^^^^^^^^ not defined
   = note: a `Path` has `name`, `stem`, `suffix`, `parent`, `parts`, `parents` and `suffixes`, and the methods `exists`, `is_file`, `is_dir`, `iterdir`, `glob`, `rglob`, `walk`, `mkdir`, `rmdir`, `open`, `read_text`, `write_text`, `read_bytes`, `write_bytes`, `with_name`, `with_stem`, `with_suffix`, `joinpath`, `match`, `relative_to`, `is_relative_to`, `is_absolute`, `absolute`, `expanduser`, `as_posix`, `rename`, `replace`, `unlink`, `touch` and `copy` (decision 0036)

error: `exists` takes no arguments
  --> main.byn:20:5
   |
20 |     path.exists(1)
   |     ^^^^^^^^^^^^^^ wrong arguments

error: `write_text` takes one `str`
  --> main.byn:21:5
   |
21 |     path.write_text()
   |     ^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `path.write_text(f"{energy}\n")`"#
    );
}

/// Joining a number, an encoding other than UTF-8, assigning a part, showing a `Path` inside
/// another value, reading a method as a value and reading the struct's own field are errors, and
/// so is a failure no `try` or `Raises` handles.
#[test]
fn path_misuse_is_reported() {
    let program = r#"
from pathlib import Path


class Run(Struct):
    out: Path


def bad(path: Path, run: Run) -> Raises[str, OSError]:
    joined = path / 3
    path.read_text(encoding="latin-1")
    path.name = "x"
    print([path.copy()], run)
    text: str = path.exists
    return path._text


def unhandled(path: Path):
    path.read_text()
"#;
    assert_eq!(
        check_one(program),
        r#"error: `/` joins a `Path` with a `Path` or a `str`, found `i64`
 --> main.byn:9:14
  |
9 |     joined = path / 3
  |              ^^^^^^^^ not a path
  = note: write the name as text, such as `path / f"step_{i}.csv"`

error: text files are UTF-8
  --> main.byn:10:29
   |
10 |     path.read_text(encoding="latin-1")
   |                             ^^^^^^^^^ not UTF-8
   = note: leave `encoding` out, or write `encoding="utf-8"`

error: a part of a `Path` cannot be assigned
  --> main.byn:11:5
   |
11 |     path.name = "x"
   |     ^^^^^^^^^ computed from the path
   = note: make a new path instead, such as `path.parent / "out.csv"`

error: a `Path` inside `list[Path]` cannot be shown yet
  --> main.byn:12:11
   |
12 |     print([path.copy()], run)
   |           ^^^^^^^^^^^^^ holds a `Path`
   = note: show each path on its own, `print(path)`, or keep its text: `str(path)`

error: a `Path` inside `Run` cannot be shown yet
  --> main.byn:12:26
   |
12 |     print([path.copy()], run)
   |                          ^^^ holds a `Path`
   = note: show each path on its own, `print(path)`, or keep its text: `str(path)`

error: `Path.exists` is a method
  --> main.byn:13:17
   |
13 |     text: str = path.exists
   |                 ^^^^^^^^^^^ not called
   = note: call it: `path.exists()`

error: `Path` has no attribute `_text`
  --> main.byn:14:12
   |
14 |     return path._text
   |            ^^^^^^^^^^ not defined
   = note: a `Path` has `name`, `stem`, `suffix`, `parent`, `parts`, `parents` and `suffixes`, and the methods `exists`, `is_file`, `is_dir`, `iterdir`, `glob`, `rglob`, `walk`, `mkdir`, `rmdir`, `open`, `read_text`, `write_text`, `read_bytes`, `write_bytes`, `with_name`, `with_stem`, `with_suffix`, `joinpath`, `match`, `relative_to`, `is_relative_to`, `is_absolute`, `absolute`, `expanduser`, `as_posix`, `rename`, `replace`, `unlink`, `touch` and `copy` (decision 0036)

error: `path.read_text` can fail with `OSError`, which is not handled here
  --> main.byn:18:5
   |
18 |     path.read_text()
   |     ^^^^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError]`"#
    );
}

/// `glob` takes one text and `mkdir` its two flags by name, and both can fail.
#[test]
fn glob_and_mkdir_are_checked() {
    let program = r#"
from pathlib import Path


def bad(path: Path) -> Raises[None, OSError]:
    path.glob()
    path.glob(3)
    path.mkdir(0o755)
    path.mkdir(mode=0o755, exist_ok=True)
    path.mkdir(exist_ok=1)


def unhandled(path: Path):
    path.mkdir()
    for found in path.glob("*.fits"):
        print(found)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `glob` takes one `str`
 --> main.byn:5:5
  |
5 |     path.glob()
  |     ^^^^^^^^^^^ wrong arguments
  = note: for example `path.glob("*.fits")`, or `path.glob("**/*.fits")` to look in every directory below too

error: expected `str`, found `i64`
 --> main.byn:6:15
  |
6 |     path.glob(3)
  |               ^ `glob` takes a `str`

error: `mkdir` takes only `parents` and `exist_ok`
 --> main.byn:7:5
  |
7 |     path.mkdir(0o755)
  |     ^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `path.mkdir(parents=True, exist_ok=True)`

error: `mkdir` takes only `parents` and `exist_ok`
 --> main.byn:8:5
  |
8 |     path.mkdir(mode=0o755, exist_ok=True)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `path.mkdir(parents=True, exist_ok=True)`

error: expected `bool`, found `i64`
 --> main.byn:9:25
  |
9 |     path.mkdir(exist_ok=1)
  |                         ^ `exist_ok` is `bool`

error: `path.mkdir` can fail with `OSError`, which is not handled here
  --> main.byn:13:5
   |
13 |     path.mkdir()
   |     ^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError]`

error: `path.glob` can fail with `OSError`, which is not handled here
  --> main.byn:14:18
   |
14 |     for found in path.glob("*.fits"):
   |                  ^^^^^^^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError]`"#
    );
}

/// The directory functions of `os` take a `str` or a `Path` and fail with `OSError`; wrong
/// arguments are reported with an example, and a function this slice does not build by name.
#[test]
fn directory_functions_are_checked() {
    let program = r#"
import os
from pathlib import Path


def good(root: Path) -> Raises[list[str], OSError]:
    os.mkdir(root)
    os.makedirs(root / "a" / "b", exist_ok=True)
    os.rename("old.txt", root / "new.txt")
    os.remove(root / "new.txt")
    here: str = os.getcwd()
    return os.listdir() + os.listdir(root)


def bad():
    os.listdir(3)
    os.makedirs("a", exist_ok=1)
    os.makedirs("a", mode=7)
    os.getcwd(1)
    os.rename("a")
    os.mkdir("x")
    os.chdir("x")
"#;
    assert_eq!(
        check_one(program),
        r#"error: expected `str`, found `i64`
  --> main.byn:15:16
   |
15 |     os.listdir(3)
   |                ^ a path is a `Path` or a `str`

error: `os.listdir` can fail with `OSError`, which is not handled here
  --> main.byn:15:5
   |
15 |     os.listdir(3)
   |     ^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError]`

error: expected `bool`, found `i64`
  --> main.byn:16:31
   |
16 |     os.makedirs("a", exist_ok=1)
   |                               ^ `exist_ok` is `bool`

error: `os.makedirs` can fail with `OSError`, which is not handled here
  --> main.byn:16:5
   |
16 |     os.makedirs("a", exist_ok=1)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError]`

error: `os.makedirs` does not take these arguments
  --> main.byn:17:5
   |
17 |     os.makedirs("a", mode=7)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `os.makedirs("runs/2026", exist_ok=True)`

error: `os.getcwd` does not take these arguments
  --> main.byn:18:5
   |
18 |     os.getcwd(1)
   |     ^^^^^^^^^^^^ wrong arguments
   = note: for example `os.getcwd()`

error: `os.rename` does not take these arguments
  --> main.byn:19:5
   |
19 |     os.rename("a")
   |     ^^^^^^^^^^^^^^ wrong arguments
   = note: for example `os.rename("out.tmp", "out.csv")`

error: `os.mkdir` can fail with `OSError`, which is not handled here
  --> main.byn:20:5
   |
20 |     os.mkdir("x")
   |     ^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError]`

error: `os.chdir` is not in Baryon yet
  --> main.byn:21:5
   |
21 |     os.chdir("x")
   |     ^^^^^^^^^^^^^ not built
   = note: so far `sys` has `argv`, `exit`, `stdin`, `stdout`, `stderr`, `platform`, `maxsize` and `byteorder`, and `os` has `environ`, `getenv`, `listdir`, `walk`, `remove`, `rename`, `mkdir`, `makedirs`, `rmdir`, `getcwd`, `getpid`, `cpu_count`, `name`, `sep`, `linesep`, `path` and `ErrorKind` (decision 0036)"#
    );
}

/// `os.path.getsize` takes one `str` or `Path`, gives an `int` and fails with `OSError`; wrong
/// arguments are reported with an example, and another function of `os.path` by name.
#[test]
fn getsize_is_checked() {
    let program = r#"
import os
from pathlib import Path


def good(file: Path) -> Raises[int, OSError]:
    return os.path.getsize(file) + os.path.getsize("out.csv")


def bad():
    os.path.getsize(3)
    os.path.getsize()
    os.path.getsize("a", follow=True)
    text: str = os.path.getsize("a")
    os.path.realpath("a")
"#;
    assert_eq!(
        check_one(program),
        r#"error: expected `str`, found `i64`
  --> main.byn:10:21
   |
10 |     os.path.getsize(3)
   |                     ^ a path is a `Path` or a `str`

error: `os.path.getsize` can fail with `OSError`, which is not handled here
  --> main.byn:10:5
   |
10 |     os.path.getsize(3)
   |     ^^^^^^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError]`

error: `os.path.getsize` does not take these arguments
  --> main.byn:11:5
   |
11 |     os.path.getsize()
   |     ^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `os.path.getsize("out.csv")`

error: `os.path.getsize` does not take these arguments
  --> main.byn:12:5
   |
12 |     os.path.getsize("a", follow=True)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `os.path.getsize("out.csv")`

error: `os.path.getsize` can fail with `OSError`, which is not handled here
  --> main.byn:13:17
   |
13 |     text: str = os.path.getsize("a")
   |                 ^^^^^^^^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError]`

error: expected `str`, found `i64`
  --> main.byn:13:17
   |
13 |     text: str = os.path.getsize("a")
   |                 ^^^^^^^^^^^^^^^^^^^^ the annotation says `str`

error: `os.path.realpath` is not in Baryon yet
  --> main.byn:14:5
   |
14 |     os.path.realpath("a")
   |     ^^^^^^^^^^^^^^^^^^^^^ not built
   = note: `os.path` has `join`, `split`, `splitext`, `basename`, `dirname`, `normpath`, `abspath`, `relpath`, `commonpath`, `commonprefix`, `isabs`, `expanduser`, `exists`, `isfile`, `isdir`, `islink`, `getsize`, `getmtime`, `getatime` and `getctime` (decision 0036)"#
    );
}
