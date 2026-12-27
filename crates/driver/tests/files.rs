//! Checking text files (decision 0036, parts 3 and 4), end to end: programs that misuse `open`,
//! a `File` or `with` go through the parser, the syntax check, the resolver and the checker, and
//! the rendered diagnostics are compared in full.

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

/// `path.open` explains the mode it is given as `open` does, and says how it is called.
#[test]
fn arguments_of_open_of_a_path_are_explained() {
    let program = r#"
from pathlib import Path


def main() -> Raises[None, OSError]:
    path = Path("data.txt")
    raw = path.open("rb")
    both = path.open("r", 1)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `open` has no mode `"rb"`
 --> main.byn:6:21
  |
6 |     raw = path.open("rb")
  |                     ^^^^ unknown mode
  = note: binary data is whole arrays: `Array.fromfile(path, f64)` and `a.tofile(path)` (decision 0036)

error: `open` of a `Path` takes an optional mode
 --> main.byn:7:12
  |
7 |     both = path.open("r", 1)
  |            ^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `path.open()` or `path.open("w")`"#
    );
}

/// `open` explains each wrong argument: the modes Python has and Baryon does not, a mode that
/// is not a literal, an encoding other than UTF-8, no path at all, and an `OSError` nobody
/// handles.
#[test]
fn open_arguments_are_explained() {
    let program = r#"
def main() -> Raises[None, OSError]:
    raw = open("data.bin", "rb")
    both = open("data.txt", "r+")
    mode = "w"
    named = open("out.txt", mode)
    latin = open("data.txt", encoding="latin-1")
    open()


def quiet():
    open("data.txt")
"#;
    assert_eq!(
        check_one(program),
        r#"error: `open` has no mode `"rb"`
 --> main.byn:2:28
  |
2 |     raw = open("data.bin", "rb")
  |                            ^^^^ unknown mode
  = note: binary data is whole arrays: `Array.fromfile(path, f64)` and `a.tofile(path)` (decision 0036)

error: `open` has no mode `"r+"`
 --> main.byn:3:29
  |
3 |     both = open("data.txt", "r+")
  |                             ^^^^ unknown mode
  = note: a file is opened to read or to write, not both

error: `open`'s mode must be written out
 --> main.byn:5:29
  |
5 |     named = open("out.txt", mode)
  |                             ^^^^ not a literal
  = note: write `"r"`, `"w"`, `"a"` or `"x"`

error: text files are UTF-8
 --> main.byn:6:39
  |
6 |     latin = open("data.txt", encoding="latin-1")
  |                                       ^^^^^^^^^ not UTF-8
  = note: leave `encoding` out, or write `encoding="utf-8"`

error: `open` takes a path and an optional mode
 --> main.byn:7:5
  |
7 |     open()
  |     ^^^^^^ wrong arguments
  = note: for example `open("data.txt")` or `open("out.txt", "w")`

error: `open` can fail with `OSError`, which is not handled here
  --> main.byn:11:5
   |
11 |     open("data.txt")
   |     ^^^^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError]`"#
    );
}

/// Using a `File` wrongly is explained: changing it through a read-only parameter, reading it
/// inside a loop over it, using it after `close()`, `with` on something that is not a file, and wrong arguments and
/// methods.
#[test]
fn file_mistakes_are_explained() {
    let program = r#"
def log(out: File) -> Raises[None, OSError]:
    out.write("x")


def main() -> Raises[None, OSError]:
    f = open("data.txt")
    for line in f:
        f.readline()
    f.close()
    f.read()
    with 3 as h:
        pass
    g = open("out.txt", "w")
    g.write(3)
    g.seek(0)
    g.read(10)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `out` is a read-only parameter, so it cannot be changed
 --> main.byn:2:5
  |
2 |     out.write("x")
  |     ^^^ changed here
  = note: take it as `InOut[File]` to use the caller's

error: `f` cannot be changed while a loop goes over it
 --> main.byn:8:9
  |
8 |         f.readline()
  |         ^ changed here
 ::: main.byn:7:17
  |
7 |     for line in f:
  |                 - the loop goes over `f` here
  = note: read the lines first, then loop over them: `for line in f.readlines():`

error: `f` was moved
  --> main.byn:10:5
   |
10 |     f.read()
   |     ^ read after the move
  ::: main.byn:9:5
   |
 9 |     f.close()
   |     - `f` moved here
   = note: a file has one owner, and `close()` or `with` ends it; open it again to read it again

error: `with` needs a `File`, found `i64`
  --> main.byn:11:10
   |
11 |     with 3 as h:
   |          ^ not a file
   = note: `with` is for `with open(...) as f:`, `with unsafe:`, and a class that defines `__enter__` and `__exit__` (decisions 0036 and 0053)

error: expected `str`, found `i64`
  --> main.byn:14:13
   |
14 |     g.write(3)
   |             ^ `write` takes a `str`

error: `File` has no method `seek`
  --> main.byn:15:5
   |
15 |     g.seek(0)
   |     ^^^^^^^^^ not defined
   = note: a `File` has `read`, `readline`, `readlines`, `write`, `flush` and `close`

error: `read` takes no arguments
  --> main.byn:16:5
   |
16 |     g.read(10)
   |     ^^^^^^^^^^ wrong arguments
   = note: `f.read()` gives the whole file; to hold less of it at once, loop over its lines: `for line in f:`"#
    );
}

/// A loop over a file reads it, so it needs a file it may change and a place for the `OSError`
/// of a failed read to go, in a `for` statement and in a comprehension alike; each line is one
/// `str`, so it does not unpack.
#[test]
fn loops_over_a_file_are_checked() {
    let program = r#"
def count(source: File) -> int:
    lines = 0
    for line in source:
        lines += 1
    return lines


def lengths(source: InOut[File]) -> list[int]:
    return [len(line) for line in source]


def main() -> Raises[None, OSError]:
    for name, value in open("data.txt"):
        print(name)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `source` is a read-only parameter, so it cannot be changed
 --> main.byn:3:17
  |
3 |     for line in source:
  |                 ^^^^^^ changed here
  = note: take it as `InOut[File]` to use the caller's

error: reading a line of the file can fail with `OSError`, which is not handled here
 --> main.byn:3:5
  |
3 |     for line in source:
  |     ^^^^^^^^^^^^^^^^^^^ can fail with `OSError`
  = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[i64, OSError]`

error: reading a line of the file can fail with `OSError`, which is not handled here
 --> main.byn:9:23
  |
9 |     return [len(line) for line in source]
  |                       ^^^^^^^^^^^^^^^^^^ can fail with `OSError`
  = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[list[i64], OSError]`

error: a value of type `str` cannot be unpacked into 2 names
  --> main.byn:13:9
   |
13 |     for name, value in open("data.txt"):
   |         ^^^^^^^^^^^ does not match the value"#
    );
}

/// What the `csv` writers and `open(..., newline=...)` do not take: a value that is no cell, a row
/// that is no row, a `dict` of numbers that is not written in the call, and any `newline` but
/// `""`. The library's own way to share a file is not for programs.
#[test]
fn rows_of_a_csv_file_are_checked() {
    let program = r#"
import csv


class Star(Struct):
    name: str


def main() -> Raises[None, OSError | ValueError]:
    star = Star("Vega")
    masses = {"Vega": 2.1}
    with open("stars.csv", "w", newline="\r\n") as f:
        rows = csv.writer(f)
        rows.writerow([star.name, 2.1, None])
        rows.writerow([star, 1])
        rows.writerow("Vega")
        rows.writerows([1, 2])
        named = csv.DictWriter(f, ["name"])
        named.writerow({"name": star})
        named.writerow({1: star.name})
        named.writerow(masses)
        rows.writerow([star.name], lineterminator="\n")
        f._share()
"#;
    assert_eq!(
        check_one(program),
        r#"error: `newline` is `""` or left out
  --> main.byn:11:41
   |
11 |     with open("stars.csv", "w", newline="\r\n") as f:
   |                                         ^^^^^^ not built
   = note: left out, every line end is read as `\n`, and `\n` is written as it is; with `newline=""` line ends are read as they are

error: a cell is text, a number, a `bool` or `None`, found `Star`
  --> main.byn:14:24
   |
14 |         rows.writerow([star, 1])
   |                        ^^^^ not one cell
   = note: write its text, for example with `str(value)`

error: `row` has type `list[str]`, found `str`
  --> main.byn:15:23
   |
15 |         rows.writerow("Vega")
   |                       ^^^^^^ type `str`
   = note: a row is a list or a tuple of text, numbers, `bool` and `None`; write another value with `str(value)`

error: `rows` has type `list[list[str]]`, found `list[i64]`
  --> main.byn:16:24
   |
16 |         rows.writerows([1, 2])
   |                        ^^^^^^ type `list[i64]`
   = note: a row is a list or a tuple of text, numbers, `bool` and `None`; write another value with `str(value)`

error: a cell is text, a number, a `bool` or `None`, found `Star`
  --> main.byn:18:33
   |
18 |         named.writerow({"name": star})
   |                                 ^^^^ not one cell
   = note: write its text, for example with `str(value)`

error: expected `str`, found `i64`
  --> main.byn:19:25
   |
19 |         named.writerow({1: star.name})
   |                         ^ a name is `str`

error: `rowdict` has type `dict[str, str]`, found `dict[str, f64]`
  --> main.byn:20:24
   |
20 |         named.writerow(masses)
   |                        ^^^^^^ type `dict[str, f64]`
   = note: a row is a `dict` from the names to text; make one with `{name: str(value) for name, value in row.items()}`

error: `writerow` has no parameter `lineterminator`
  --> main.byn:21:36
   |
21 |         rows.writerow([star.name], lineterminator="\n")
   |                                    ^^^^^^^^^^^^^^ unknown parameter

error: `File` has no method `_share`
  --> main.byn:22:9
   |
22 |         f._share()
   |         ^^^^^^^^^^ not defined
   = note: a `File` has `read`, `readline`, `readlines`, `write`, `flush` and `close`"#
    );
}

/// A `File` has methods alone: an attribute Python's files have is an error where it is read, which
/// shows what to write instead (roadmap 1.7.137).
#[test]
fn a_file_has_no_attributes() {
    let program = r#"
def main() -> Raises[None, OSError]:
    with open("notes.txt") as f:
        print(f.name.upper(), f.closed)
        kept = f.encoding
"#;
    assert_eq!(
        check_one(program),
        r#"error: `File` has no attribute `name`
 --> main.byn:3:15
  |
3 |         print(f.name.upper(), f.closed)
  |               ^^^^^^ not defined
  = note: the name is the path the file was opened with; keep that in a variable: `path = "notes.txt"`, then `with open(path) as f:`

error: `File` has no attribute `closed`
 --> main.byn:3:31
  |
3 |         print(f.name.upper(), f.closed)
  |                               ^^^^^^^^ not defined
  = note: a closed file cannot be used, which the compiler checks, so there is nothing to ask

error: `File` has no attribute `encoding`
 --> main.byn:4:16
  |
4 |         kept = f.encoding
  |                ^^^^^^^^^^ not defined
  = note: a `File` has `read`, `readline`, `readlines`, `write`, `flush` and `close`"#
    );
}
