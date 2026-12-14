//! Two seams of the one-statement exclusivity rule, end to end through the type checker.
//!
//! A built-in method that changes its receiver, such as `list.append`, does not pass its
//! arguments through the one-call check, so a value moved out of a display of the receiver
//! reached it unchecked, and `node.kids.append(node)` leaked where `node.kids = [node]` is
//! refused (roadmap 1.9.418, issue #1173, re-scan S45). And a call inside a view's
//! arguments, such as the shape of `m.reshape(eat_text(s), 2)[0, 0]`, was never seen by the
//! walk over an indexed place (roadmap 1.9.419, issue #1174, re-scan S46). Before, each form
//! below freed memory twice, read freed memory, or printed a value Python would not.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean.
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

/// The declarations the programs below share; `main` ends with the statement under test.
const SHARED: &str = "class Cat(Struct):
    name: str
    lives: list[i64]


class Node(Struct):
    kids: list[Node]


def eat_text(s: Owned[str]) -> i64:
    return 2


def rename(c: InOut[Cat]) -> i64:
    c.name = f\"New{2}\"
    return 2


def join(a: str, x: f64) -> str:
    return f\"{a} {x}\"


def main() -> None:
    xs = [1, 2, 3]
    ys = [4]
    s = f\"Tom{1}\"
    cat = Cat(f\"Tom{1}\", [1, 2])
    node = Node([])
    m = Array.zeros(4)
";

/// The program with `statement` as the last line of `main`.
fn program(statement: &str) -> String {
    format!("{SHARED}    {statement}\n")
}

#[test]
fn a_built_in_change_beside_a_move_of_its_receiver_is_reported() {
    assert_eq!(
        check_one(&program("xs.append([xs][0][1])")),
        "error: `xs` is changed by this call and also passed to it
  --> main.byn:30:16
   |
30 |     xs.append([xs][0][1])
   |                ^^ `xs` is moved here
  ::: main.byn:30:5
   |
30 |     xs.append([xs][0][1])
   |     -- `xs` is changed here
   = note: the call would change a value it also takes; pass a copy: `xs.copy()`"
    );
    for (statement, variable) in [
        ("cat.lives.append((cat, 7)[1])", "cat.lives"),
        ("node.kids.append(node)", "node.kids"),
    ] {
        let report = check_one(&program(statement));
        let header = format!("error: `{variable}` is changed by this call and also passed to it");
        assert!(report.starts_with(&header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
    for statement in [
        "xs.append([ys][0][0])",
        "xs.append([xs.copy()][0][1])",
        "xs.append(xs[1])",
        "cat.lives.append(len(cat.name))",
        "print(len([c for c in \"ab\"]))",
    ] {
        assert_eq!(check_one(&program(statement)), "", "{statement}");
    }
}

#[test]
fn a_call_in_a_view_inside_an_indexed_place_is_checked() {
    assert_eq!(
        check_one(&program("print(join(s, m.reshape(eat_text(s), 2)[0, 0]))")),
        "error: `s` is moved by a call in this statement and is also used in it
  --> main.byn:30:16
   |
30 |     print(join(s, m.reshape(eat_text(s), 2)[0, 0]))
   |                ^ `s` is used here
  ::: main.byn:30:29
   |
30 |     print(join(s, m.reshape(eat_text(s), 2)[0, 0]))
   |                             ----------- this call moves `s`
   = note: the rest of the statement may see `s` before or after the call; compute one of \
         them in a statement of its own: `value = eat_text(s)`"
    );
    for (statement, verb) in [
        ("print(f\"{s} {m.reshape(eat_text(s), 2)[0, 0]}\")", "moved"),
        (
            "with unsafe:\n        print(join(s, m.reshape(eat_text(s), 2).unchecked[0, 0]))",
            "moved",
        ),
        (
            "print(join(cat.name, m.reshape(rename(cat), 2)[0, 0]))",
            "changed",
        ),
    ] {
        let report = check_one(&program(statement));
        assert!(report.starts_with("error: `"), "{statement}: {report}");
        assert!(
            report.contains(&format!("is {verb} by a call in this statement")),
            "{statement}: {report}"
        );
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
    assert_eq!(
        check_one(&program("print(join(s, m.reshape(2, 2)[0, 0]))")),
        ""
    );
}
