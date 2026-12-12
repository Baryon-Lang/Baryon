//! A `match` whose subject's type holds a type parameter must handle every value, as any other
//! `match` must (roadmap 1.9.437, issue #1194, re-scan S48, memory-unsafe). A type parameter
//! stands for types whose values only a wildcard or a bare capture covers, so its part of the
//! subject needs one; `None`, union members and tuple items are checked as usual. Before, the
//! check skipped such subjects, and a value no case matched ran off the end of the `match`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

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

/// A `match` on a value of a type parameter with only literal cases is reported, with the
/// advice to add `case _:`.
#[test]
fn a_match_on_a_type_parameter_needs_a_wildcard() {
    let program = r#"
def kind[T: Number](x: T) -> str:
    match x:
        case 1:
            return f"one{1}"
        case 2:
            return f"two{2}"
    return f"other{3}"
"#;
    assert_eq!(
        check_one(program),
        "\
error: this `match` does not handle every value of type `T`
 --> main.byn:2:11
  |
2 |     match x:
  |           ^ not every value is handled
  = note: add `case _:` at the end; a `case` with an `if` guard may not match, so it does not \
         count"
    );
}

/// A type parameter inside an optional, a field or a tuple is covered only by a wildcard or a
/// capture; the other parts are checked as usual.
#[test]
fn a_type_parameter_inside_the_subject_needs_a_wildcard() {
    let shared = r"
class Stack[T](Struct):
    top: T | None


def peek[T](stack: Stack[T], pair: tuple[T, i64], xs: list[T]) -> i64:
";
    for body in [
        "    match stack.top:\n        case None:\n            return 0\n    return 1\n",
        "    match pair:\n        case (_, 1):\n            return 0\n    return 1\n",
        "    match xs[0]:\n        case _ if len(xs) > 5:\n            return 0\n    return 1\n",
    ] {
        let report = check_one(&format!("{shared}{body}"));
        assert!(
            report.starts_with("error: this `match` does not handle"),
            "{body}: {report}"
        );
    }
    for body in [
        "    match stack.top:\n        case None:\n            return 0\n        case top:\n            return 1\n",
        "    match pair:\n        case (_, 1):\n            return 0\n        case (first, _):\n            return 1\n",
    ] {
        assert_eq!(check_one(&format!("{shared}{body}")), "", "{body}");
    }
}
