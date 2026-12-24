//! Checking text tables (decision 0043), end to end: programs that misuse `Array.loadtxt` and
//! `Array.savetxt` go through the parser, the syntax check, the resolver and the checker, and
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

/// Calls that are right check with no diagnostic: both ranks of each function, `dtype` by
/// position and keyword, and every keyword the first version takes.
#[test]
fn every_built_form_checks() {
    let program = r##"
def main() -> Raises[None, OSError | ValueError]:
    table = Array.loadtxt("t.csv", f64, comments="%", delimiter=",", skiprows=1, max_rows=9)
    column: Array[f64, 1] = Array.loadtxt("c.txt", dtype=f64)
    Array.savetxt("t.txt", table, delimiter=",", newline="\n", header="x", footer="y", comments="# ")
    Array.savetxt(fname="c.txt", X=column)
    both: Array[f64, 2] = Array.loadtxt("t.csv", usecols=(0, 2), delimiter=",")
    one: Array[f64, 1] = Array.loadtxt("t.csv", usecols=1)
    alone: Array[f64, 1] = Array.loadtxt("t.csv", usecols=[1])
    wide: Array[f64, 2] = Array.loadtxt("t.csv", usecols=1)
    Array.savetxt("t.txt", both, fmt=("%d", "%.3f"))
    Array.savetxt("t.txt", fmt="%d", X=one)
    print(alone.shape, wide.shape)
"##;
    assert_eq!(check_one(program), "");
}

/// Keywords `NumPy` has that the first version does not take, an element type other than `f64`,
/// an array of the wrong rank or type, too many positional arguments, and an unhandled error.
#[test]
fn what_is_not_built_is_named() {
    let program = r##"
def main() -> Raises[None, OSError | ValueError]:
    a = Array.loadtxt("t.txt", ndmin=1)
    b = Array.loadtxt("t.txt", i64)
    c = Array.loadtxt("t.txt", f64, "#")
    Array.savetxt("t.txt", a, encoding="utf8")
    cube = Array.zeros((2, 2, 2))
    Array.savetxt("t.txt", cube)
    counts = Array.zeros((2,), i64)
    Array.savetxt("t.txt", counts)
    Array.savetxt("t.txt")


def careless() -> None:
    table = Array.loadtxt("t.txt")
"##;
    assert_eq!(
        check_one(program),
        r##"error: `Array.loadtxt` does not take `ndmin` yet
 --> main.byn:2:32
  |
2 |     a = Array.loadtxt("t.txt", ndmin=1)
  |                                ^^^^^ not built yet
  = note: decision 0043 lists what the first version takes; until then, `open`, `str` methods and f-strings do it by hand

error: `Array.loadtxt` reads `f64` numbers only in this version
 --> main.byn:3:32
  |
3 |     b = Array.loadtxt("t.txt", i64)
  |                                ^^^ not built yet
  = note: leave out `dtype`, or write `dtype=f64`, and convert the array after

error: `Array.loadtxt` takes `fname` and `dtype` by position
 --> main.byn:4:9
  |
4 |     c = Array.loadtxt("t.txt", f64, "#")
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ too many by position
  = note: pass the rest by keyword, such as `delimiter=","`

error: `Array.savetxt` does not take `encoding` yet
 --> main.byn:5:31
  |
5 |     Array.savetxt("t.txt", a, encoding="utf8")
  |                               ^^^^^^^^ not built yet
  = note: decision 0043 lists what the first version takes; until then, `open`, `str` methods and f-strings do it by hand

error: `Array.savetxt` writes an `Array[f64, 1]` or `Array[f64, 2]`, found `Array[f64, 3]`
 --> main.byn:7:28
  |
7 |     Array.savetxt("t.txt", cube)
  |                            ^^^^ cannot be written as a table
  = note: a text table has rows and columns; write one slice at a time

error: `Array.savetxt` writes an `Array[f64, 1]` or `Array[f64, 2]`, found `Array[i64, 1]`
 --> main.byn:9:28
  |
9 |     Array.savetxt("t.txt", counts)
  |                            ^^^^^^ cannot be written as a table
  = note: convert the elements to `f64` first: `a.astype(f64)`

error: `Array.savetxt` needs the array to write
  --> main.byn:10:5
   |
10 |     Array.savetxt("t.txt")
   |     ^^^^^^^^^^^^^^^^^^^^^^ no array
   = note: for example `Array.savetxt("out.txt", table)`

error: `Array.loadtxt` can fail with `OSError`, which is not handled here
  --> main.byn:14:13
   |
14 |     table = Array.loadtxt("t.txt")
   |             ^^^^^^^^^^^^^^^^^^^^^^ can fail with `OSError`
   = note: catch it with `try:` and `except OSError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError]`

error: `Array.loadtxt` can fail with `ValueError`, which is not handled here
  --> main.byn:14:13
   |
14 |     table = Array.loadtxt("t.txt")
   |             ^^^^^^^^^^^^^^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError]`"##
    );
}

/// A `usecols` that is not a whole number or whole numbers, a `fmt` that is not text, and the
/// `ValueError` a call with `fmt` can fail with, which one without it cannot (roadmap 1.14.48).
#[test]
fn wrong_columns_and_formats_are_named() {
    let program = r#"
def main() -> Raises[None, OSError | ValueError]:
    a = Array.loadtxt("t.txt", usecols=1.5)
    b = Array.loadtxt("t.txt", usecols="x")
    Array.savetxt("t.txt", Array.zeros((2, 2)), fmt=3)


def careless() -> Raises[None, OSError]:
    Array.savetxt("t.txt", Array.zeros(2))
    Array.savetxt("t.txt", Array.zeros(2), fmt="%d")
"#;
    assert_eq!(
        check_one(program),
        r#"error: `usecols` has type `list[i64]`, found `f64`
 --> main.byn:2:40
  |
2 |     a = Array.loadtxt("t.txt", usecols=1.5)
  |                                        ^^^ type `f64`

error: `usecols` has type `list[i64]`, found `list[str]`
 --> main.byn:3:40
  |
3 |     b = Array.loadtxt("t.txt", usecols="x")
  |                                        ^^^ type `list[str]`

error: `fmt` has type `str`, found `i64`
 --> main.byn:4:53
  |
4 |     Array.savetxt("t.txt", Array.zeros((2, 2)), fmt=3)
  |                                                     ^ type `i64`

error: `Array.savetxt` can fail with `ValueError`, which is not handled here
 --> main.byn:9:5
  |
9 |     Array.savetxt("t.txt", Array.zeros(2), fmt="%d")
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `ValueError`
  = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError]`"#
    );
}

/// `Array.savetxt` computes its path before its array, as written (roadmap 1.9.1145, Neon's
/// issue #1563): the checker took the array first, so it missed that `take` had moved `s` when
/// `fail` raised, and the handler read freed text.
#[test]
fn the_path_of_savetxt_is_computed_first() {
    let program = r#"class Boom(Exception):
    pass


def fail() -> Raises[Array[f64, 1], Boom]:
    raise Boom()


def take(s: Owned[str]) -> str:
    return s


def main() -> Raises[None, OSError]:
    s = f"out{1}.txt"
    try:
        Array.savetxt(take(s), fail())
    except Boom:
        print(s)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `s` was moved
  --> main.byn:18:15
   |
18 |         print(s)
   |               ^ read after the move
  ::: main.byn:16:28
   |
16 |         Array.savetxt(take(s), fail())
   |                            - `s` moved here
   = note: a value has one owner, so once it is moved `s` no longer holds it; to keep both, move a copy: `Array.savetxt(take(s.copy()), fail())`"
    );
}
