//! Built-in calls and loops that Python runs and no stage builds yet, refused by the checker
//! with what to write instead (roadmap 1.9.1420 and 1.9.2083, issues #2071 and #2070). Each
//! passed `check` and stopped `build`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The messages of the errors in `found`, in order, without their code and notes.
fn messages(found: &str) -> Vec<&str> {
    found
        .lines()
        .filter_map(|line| line.strip_prefix("error: "))
        .collect()
}

/// A program whose `main` runs `statements` where a value of each kind is in scope.
fn program(statements: &[&str]) -> String {
    let statements = statements.join("\n        ");
    format!(
        "\
from pathlib import Path


class Row(Struct):
    a: i64


class Countdown(Struct):
    n: i64

    def __next__(self: InOut[Self]) -> Raises[i64, StopIteration]:
        if self.n == 0:
            raise StopIteration()
        self.n -= 1
        return self.n


def main() -> Raises[None, OSError]:
    xs = [2, 1]
    names = [\"b\", \"a\"]
    pairs = [(1, 2), (0, 3)]
    pair = (1, 2)
    maybe: i64 | None = None
    d = {{\"a\": 1}}
    grid = Array([[1.0, 2.0]])
    df = DataFrame([Row(1)])
    with open(\"a.txt\") as f:
        {statements}
"
    )
}

/// Every call of a built-in that no later stage builds names the call and the type.
#[test]
fn built_in_calls_that_no_stage_builds_are_errors() {
    let cases = [
        ("print(list(xs))", "`list` of `list[i64]` is not built yet"),
        ("print(list(\"abc\"))", "`list` of `str` is not built yet"),
        ("print(list(f))", "`list` of `File` is not built yet"),
        (
            "print(list(pair))",
            "`list` of `tuple[i64, i64]` is not built yet",
        ),
        (
            "print(list(grid))",
            "`list` of `Array[f64, 2]` is not built yet",
        ),
        (
            "print(tuple(xs))",
            "`tuple` of `list[i64]` is not built yet",
        ),
        (
            "print(tuple(d))",
            "`tuple` of `dict[str, i64]` is not built yet",
        ),
        (
            "print(dict(d))",
            "`dict` of `dict[str, i64]` is not built yet",
        ),
        (
            "print(dict(pairs))",
            "`dict` of `list[tuple[i64, i64]]` is not built yet",
        ),
        ("print(str(5))", "`str` of `i64` is not built yet"),
        ("print(str(xs))", "`str` of `list[i64]` is not built yet"),
        ("print(str(Row(1)))", "`str` of `Row` is not built yet"),
        (
            "print(str(maybe))",
            "`str` of `i64 | None` is not built yet",
        ),
        ("print(bool(5))", "`bool` of `i64` is not built yet"),
        ("print(bool(xs))", "`bool` of `list[i64]` is not built yet"),
        ("print(min(f))", "`min` of `File` is not built yet"),
        ("print(max(f))", "`max` of `File` is not built yet"),
        (
            "print(max(df))",
            "`max` of `DataFrame[Row]` is not built yet",
        ),
        (
            "print(len(pair))",
            "`len` of `tuple[i64, i64]` is not built yet",
        ),
        ("print(len(f))", "a value of type `File` has no length"),
        ("print(f)", "`print` of a file is not built yet"),
        ("print(len())", "`len` of 0 values is not built"),
        ("print(str())", "`str` of 0 values is not built"),
        (
            "for row in grid:\n            print(1)",
            "a loop over an array of rank 2 or more is not built yet",
        ),
        (
            "for i, row in enumerate(grid):\n            print(i)",
            "a loop over an array of rank 2 or more is not built yet",
        ),
    ];
    let (statements, expected): (Vec<&str>, Vec<&str>) = cases.into_iter().unzip();
    assert_eq!(messages(&check_one(&program(&statements))), expected);
}

/// The calls that build still pass the check.
#[test]
fn built_in_calls_that_build_pass_the_check() {
    let statements = [
        "print(str(\"a\"), str(Path(\"a\")), str(Array(names)))",
        "print(bool(xs[0] > 1), min(xs), max(xs), min(grid[0, :]))",
        "print(sorted(xs), sorted(names), sorted([2.5, 1.5]))",
        "print(1, file=f)",
        "print(sorted(xs, reverse=True), min(names))",
        "print(len(xs), len(d), len(\"abc\"), len(df), len(grid))",
        "for x in Countdown(len([y for y in xs])):\n            print(x)",
        "for i, y in enumerate([y for y in xs]):\n            print(i, y)",
    ];
    assert_eq!(check_one(&program(&statements)), "");
}

/// A comprehension over an iterator class is an error wherever it stands, also inside the
/// iterator of a `for` statement, whose own iterator may be such a class.
#[test]
fn a_comprehension_over_an_iterator_class_in_a_loop_header_is_an_error() {
    let loops = [
        "for x in [y for y in Countdown(3)]:\n            print(x)",
        "for x in {y: 1 for y in Countdown(3)}:\n            print(x)",
        "for x in reversed([y for y in Countdown(3)]):\n            print(x)",
        "for x in range(len([y for y in Countdown(3)])):\n            print(x)",
        "for x in Countdown(len([y for y in Countdown(3)])):\n            print(x)",
    ];
    assert_eq!(
        messages(&check_one(&program(&loops))),
        ["a comprehension over a class with `__next__` or `__iter__` is not built yet"; 5]
    );
}

/// The whole text of the reports, with what to write instead.
#[test]
fn the_reports_say_what_to_write_instead() {
    let program = "\
def main() -> Raises[None, OSError]:
    xs = [2, 1]
    print(list(xs), tuple(xs), str(xs[0]), bool(xs[0]))
    with open(\"a.txt\") as f:
        print(list(f))
    for row in Array([[1.0, 2.0]]):
        print(1)
";
    assert_eq!(
        check_one(program),
        "\
error: `list` of `list[i64]` is not built yet
 --> main.byn:3:16
  |
3 |     print(list(xs), tuple(xs), str(xs[0]), bool(xs[0]))
  |                ^^ not built yet
  = note: copy it: `xs.copy()`

error: `tuple` of `list[i64]` is not built yet
 --> main.byn:3:27
  |
3 |     print(list(xs), tuple(xs), str(xs[0]), bool(xs[0]))
  |                           ^^ not built yet
  = note: a tuple's length is part of its type, so write its items, `(a, b)`, or keep a list

error: `str` of `i64` is not built yet
 --> main.byn:3:36
  |
3 |     print(list(xs), tuple(xs), str(xs[0]), bool(xs[0]))
  |                                    ^^^^^ not built yet
  = note: write it as text: `f\"{x}\"`

error: `bool` of `i64` is not built yet
 --> main.byn:3:49
  |
3 |     print(list(xs), tuple(xs), str(xs[0]), bool(xs[0]))
  |                                                 ^^^^^ not built yet
  = note: write the test: `x != 0` for a number, or `len(xs) > 0` for a list

error: `list` of `File` is not built yet
 --> main.byn:5:20
  |
5 |         print(list(f))
  |                    ^ not built yet
  = note: read its lines into a list first: `lines = f.readlines()`

error: a loop over an array of rank 2 or more is not built yet
 --> main.byn:6:16
  |
6 |     for row in Array([[1.0, 2.0]]):
  |                ^^^^^^^^^^^^^^^^^^^ its rows
  = note: count the rows: `for i in range(a.shape[0])`, and read `a[i, :]`"
    );
}

/// `str` of a type parameter's value is refused under every bound, with the f-string that builds,
/// and `sum` of a `Float` one's values takes a start of that type only (roadmap 1.7.32).
#[test]
fn a_type_parameter_value_is_refused_with_what_builds() {
    let found = check_one(
        "\
def text[T](value: T) -> str:
    return str(value)


def total[T: Float](values: list[T]) -> T:
    return sum(values, 0)


def main():
    print(text(5), total([1.5]))
",
    );
    assert_eq!(
        found,
        "\
error: `str` of `T` is not built yet
 --> main.byn:2:16
  |
2 |     return str(value)
  |                ^^^^^ not built yet
  = note: write it as text: `f\"{x}\"`

error: `sum` of `T` values starts from a `T`, found `i64`
 --> main.byn:6:24
  |
6 |     return sum(values, 0)
  |                        ^ different types
  = note: convert the start: `T(0)`"
    );
}
