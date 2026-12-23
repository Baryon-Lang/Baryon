//! Values of the wrong type given to an operator, an index or a built-in, end to end through
//! the type checker: found by the pre-tag re-scans as R36 to R40 (roadmap 1.9.423 to 1.9.427).
//! Python raises `TypeError` for most of these at run time, or answers `False` for a comparison
//! that can never hold; before, each passed the checker and stopped in a later stage with a
//! message about the compiler instead of the program, or built and answered wrong.

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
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

/// The declarations the programs below share, then `main` with `statement` in it. The
/// statement sits on line 18.
fn program(statement: &str) -> String {
    format!(
        r#"
class Color(Enum):
    RED = 1
    GREEN = 2


class P(Struct, Copy):
    x: int


def main() -> None:
    red = Color.RED
    xs = [1, 2, 3]
    names = [f"a{{1}}"]
    d = {{"a": 1}}
    p = P(1)
    t = (1, 2)
    maybe: i64 | None = None
    {statement}
"#
    )
}

/// An enum member compared with a value of another type is an error, for `==` and `!=` as for
/// ordering: Python answers `False` for `==`, which hides the mistake (roadmap 1.9.424).
#[test]
fn an_enum_compared_with_another_type_is_reported() {
    assert_eq!(
        check_one(&program("print(red == 0.0)")),
        "\
error: `==` cannot compare `Color` and `f64`
  --> main.byn:18:14
   |
18 |     print(red == 0.0)
   |              ^^^^^^^ different types
   = note: an enum member equals only a member of its own enum"
    );
    for statement in [
        "print(red != 1)",
        "print(red < None)",
        "print(red == maybe)",
    ] {
        let report = check_one(&program(statement));
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
    assert!(
        check_one(&program("print(red < Color.GREEN)"))
            .starts_with("error: `<` cannot order `Color` values")
    );
}

/// `in` on a list compares in the type both sides convert to, as `==` does; a value that can
/// never equal an element is an error (roadmap 1.9.423).
#[test]
fn a_list_search_that_can_never_match_is_reported() {
    assert_eq!(
        check_one(&program("print(\"1\" in xs)")),
        "\
error: `in` cannot find a `str` in a `list[i64]`
  --> main.byn:18:14
   |
18 |     print(\"1\" in xs)
   |              ^^^^^^ never equal"
    );
    assert!(
        check_one(&program("print(red in xs)"))
            .starts_with("error: `in` cannot find a `Color` in a `list[i64]`")
    );
}

/// An enum member, a struct, a tuple or a dict is no index or slice bound (roadmap 1.9.426).
#[test]
fn a_value_that_is_not_an_integer_cannot_index_or_bound_a_slice() {
    assert_eq!(
        check_one(&program("print(xs[red])")),
        "\
error: an index must be an integer, found `Color`
  --> main.byn:18:14
   |
18 |     print(xs[red])
   |              ^^^ not an integer"
    );
    for statement in ["print(xs[1:p])", "print(xs[:t])", "print(names[d])"] {
        let report = check_one(&program(statement));
        assert!(
            report.starts_with("error: an index must be an integer"),
            "{statement}: {report}"
        );
    }
}

/// `pop` with an index says it is not built yet, instead of stopping in a later stage
/// (roadmap 1.9.427).
#[test]
fn pop_with_an_index_is_not_built_yet() {
    assert_eq!(
        check_one(&program("print(xs.pop(0))")),
        "\
error: `pop` with an index is not built yet
  --> main.byn:18:11
   |
18 |     print(xs.pop(0))
   |           ^^^^^^^^^ not built yet
   = note: `xs.pop()` takes the last element (roadmap 1.9.427)"
    );
}

/// Built-ins and operators given a value of a type they cannot take are errors at the call
/// (roadmap 1.9.425).
#[test]
fn a_built_in_or_operator_given_the_wrong_type_is_reported() {
    assert_eq!(
        check_one(&program("print(abs(\"text\"))")),
        "\
error: a value of type `str` has no absolute value
  --> main.byn:18:15
   |
18 |     print(abs(\"text\"))
   |               ^^^^^^ not a number"
    );
    for (statement, header) in [
        (
            "print(round([1]))",
            "error: `round` takes a number, found `list[i64]`",
        ),
        (
            "print(len(red))",
            "error: a value of type `Color` has no length",
        ),
        ("print(p + 1)", "error: `+` cannot combine `P` and `i64`"),
        (
            "print(xs - xs)",
            "error: `-` cannot combine `list[i64]` and `list[i64]`",
        ),
        (
            "print(list(5))",
            "error: `list` needs a sequence, found `i64`",
        ),
        // These checked clean and stopped the build (roadmap 1.9.2074).
        (
            "print(list(d))",
            "error: `list` of a `dict` is not built yet",
        ),
        ("print(min(d))", "error: `min` of a `dict` is not built yet"),
        (
            "print(max(p))",
            "error: `max` of one value needs a sequence, found `P`",
        ),
        (
            "print(int(p))",
            "error: a value of type `P` cannot be converted to `int`",
        ),
        (
            "for c in red:\n        print(c)",
            "error: a value of type `Color` cannot be looped",
        ),
        (
            "print(f\"{xs:>5}\")",
            "error: a value of type `list[i64]` takes no format",
        ),
    ] {
        let report = check_one(&program(statement));
        assert!(report.starts_with(header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
}

/// The same operators and built-ins on the types they take still check clean.
#[test]
fn the_right_types_still_check_clean() {
    for statement in [
        "print(red == Color.GREEN, red != Color.RED)",
        "print(1.0 in xs, 2 in xs, \"a1\" in names)",
        "print(xs.pop())",
        "print(xs[t[0]], xs[1:t[1]])",
        "print(abs(-1), round(1.5), len(d), max(xs))",
        "print(xs + xs, xs * 2, t + t, f\"{red}\")",
        "print(maybe == None, xs == xs)",
    ] {
        assert_eq!(check_one(&program(statement)), "", "{statement}");
    }
}

/// Unpacking a list whose elements own memory moves it, as unpacking a tuple does; one of
/// numbers is only read (roadmap 1.9.428).
#[test]
fn unpacking_a_list_moves_what_owns_memory() {
    assert_eq!(check_one(&program("a, b = xs\n    print(a, b, xs)")), "");
    let report = check_one(&program("a, b = names\n    print(a, b, names)"));
    assert!(report.starts_with("error: `names` was moved"), "{report}");
}

/// Forms the re-scan's tables reached that are not built yet, and orderings Python refuses,
/// stop at the check with an error that names the form, never in a later stage (roadmap
/// 1.9.428).
#[test]
fn forms_not_built_yet_are_named_at_the_check() {
    assert_eq!(
        check_one(&program("print(abs(range(3)))")),
        "\
error: `range` outside a `for` loop is not built yet
  --> main.byn:18:15
   |
18 |     print(abs(range(3)))
   |               ^^^^^^^^ not built yet
   = note: loop over it, or make a list: `[i for i in range(n)]` (roadmap 1.9.428)"
    );
    for (statement, header) in [
        ("print(3 in t)", "error: `in` on a tuple is not built yet"),
        ("print(max(t))", "error: `max` of a tuple is not built yet"),
        (
            "print(xs < xs)",
            "error: `<` on `list[i64]` values is not built yet",
        ),
        (
            "print(xs < names)",
            "error: `<` cannot order `list[i64]` and `list[str]`",
        ),
        (
            "print(\"%d\" % t)",
            "error: `%` formatting of text is not built yet",
        ),
        (
            "print(bool(Array([1.5, 2.5])))",
            "error: `bool` of an array has no single answer, found `Array[f64, 1]`",
        ),
        // This checked clean and stopped the build (roadmap 1.9.1420).
        (
            "print(bool(Array([1, 2]).astype(u8)))",
            "error: `bool` of `Array[u8, 1]` is not built yet",
        ),
        (
            "print(min(xs, xs))",
            "error: `min` of several values takes numbers",
        ),
    ] {
        let report = check_one(&program(statement));
        assert!(report.starts_with(header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
    for statement in [
        "for i, x in enumerate(xs):\n        print(i, x)",
        "print([i for i in range(3)], p.copy().x)",
    ] {
        assert_eq!(check_one(&program(statement)), "", "{statement}");
    }
}
