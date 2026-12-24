//! `_`, the name that holds nothing (decision 0113): any value may be given to it, of any type,
//! and reading it is an error. Every diagnostic is compared by its full text.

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

/// Each `_` holds nothing, so a loop, a comprehension, an unpacking and an assignment may each
/// give it a value of another type (decision 0113).
#[test]
fn each_unused_name_takes_any_type() {
    let program = r#"
def f(_: int, x: int) -> int:
    for _ in ["a", "b"]:
        pass
    return x


def main():
    for _ in range(2):
        for _ in ["a"]:
            pass
    slope, _ = (1.5, "unit")
    _, _ = (1, "x")
    (a, _), _ = ((1, 2.0), "z")
    _ = [1]
    _: str = "text"
    print(slope, a, [0 for _, _ in [(1, "a")]], f(_=1, x=2))
    for __ in range(2):
        print(__)
"#;
    assert_eq!(check_one(program), r"");
}

/// `_` holds nothing: reading it in a loop, a comprehension, a call, `+=` or from a parameter
/// is an error that says what to write.
#[test]
fn reading_an_unused_name_says_what_to_write() {
    let program = r"
def h(_: int, x: int) -> int:
    return x + _


def main():
    for _ in range(2):
        print(_)
    print([_ for _ in range(2)])
    _ += 1
";
    assert_eq!(
        check_one(program),
        r"error: `_` holds nothing, so it cannot be read
 --> main.byn:2:16
  |
2 |     return x + _
  |                ^ read here
  = note: `_` stands for a value the program does not need; to use the value, write a name such as `value` in place of `_`, where it is set and here

error: `_` holds nothing, so it cannot be read
 --> main.byn:7:15
  |
7 |         print(_)
  |               ^ read here
  = note: `_` stands for a value the program does not need; to use the value, write a name such as `value` in place of `_`, where it is set and here

error: `_` holds nothing, so it cannot be read
 --> main.byn:8:12
  |
8 |     print([_ for _ in range(2)])
  |            ^ read here
  = note: `_` stands for a value the program does not need; to use the value, write a name such as `value` in place of `_`, where it is set and here

error: `_` holds nothing, so it cannot be read
 --> main.byn:9:5
  |
9 |     _ += 1
  |     ^ read here
  = note: `_` stands for a value the program does not need; to use the value, write a name such as `value` in place of `_`, where it is set and here"
    );
}

/// `with ... as _` holds the file open for the block, but the block cannot use it.
#[test]
fn an_unused_file_cannot_be_read() {
    let program = r#"
def main() -> Raises[None, OSError]:
    with open("a.txt", "w") as _:
        _.write("x")
"#;
    assert_eq!(
        check_one(program),
        r#"error: `_` holds nothing, so it cannot be read
 --> main.byn:3:9
  |
3 |         _.write("x")
  |         ^ read here
  = note: `_` stands for a value the program does not need; to use the value, write a name such as `value` in place of `_`, where it is set and here"#
    );
}

/// An import named `_` builds, and reading it is the same error.
#[test]
fn a_module_name_may_not_be_read_as_unused() {
    let program = r"
from math import sqrt as _


def main():
    print(_(4.0))
";
    assert_eq!(
        check_one(program),
        r"error: `_` holds nothing, so it cannot be read
 --> main.byn:5:11
  |
5 |     print(_(4.0))
  |           ^ read here
  = note: `_` stands for a value the program does not need; to use the value, write a name such as `value` in place of `_`, where it is set and here"
    );
}

/// `_ = xs` moves `xs`, as giving it to any name does.
#[test]
fn a_value_given_to_an_unused_name_is_moved() {
    let program = r"
def main():
    xs = [1]
    _ = xs
    print(xs)
";
    assert_eq!(
        check_one(program),
        r"error: `xs` was moved
 --> main.byn:4:11
  |
4 |     print(xs)
  |           ^^ read after the move
 ::: main.byn:3:9
  |
3 |     _ = xs
  |         -- `xs` moved here
  = note: a value has one owner, so once it is moved `xs` no longer holds it; to keep both, move a copy: `_ = xs.copy()`"
    );
}

/// `_ = f()` does not hide that `f` can raise.
#[test]
fn an_unused_result_still_raises() {
    let program = r#"
def risky(n: int) -> Raises[int, ValueError]:
    if n > 1:
        raise ValueError("big")
    return n


def main():
    _ = risky(1)
"#;
    assert_eq!(
        check_one(program),
        r"error: `risky` can fail with `ValueError`, which is not handled here
 --> main.byn:8:9
  |
8 |     _ = risky(1)
  |         ^^^^^^^^ can fail with `ValueError`
  = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, ValueError]`"
    );
}

/// An annotation on `_` still checks the value.
#[test]
fn an_annotation_on_an_unused_name_is_checked() {
    let program = r#"
def main():
    _: int = "a"
"#;
    assert_eq!(
        check_one(program),
        r#"error: expected `i64`, found `str`
 --> main.byn:2:14
  |
2 |     _: int = "a"
  |              ^^^ the annotation says `i64`"#
    );
}
