//! What the checker takes as a swap, `xs[i], xs[j] = xs[j], xs[i]`, of values that own memory
//! (roadmap 1.7.84), and what stays a move out of an element.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks a function that runs `statement` on its `InOut` parameters, and returns every
/// diagnostic, rendered and joined by blank lines.
fn check(statement: &str) -> String {
    let program = format!(
        "class Node(Struct):
    left: list[int]
    right: list[int]
    kids: list[Node]


def pick(n: int) -> int:
    return n


def change(
    xs: InOut[list[str]], ys: InOut[list[str | None]], rows: InOut[list[list[int]]],
    order: InOut[list[int]], d: InOut[dict[str, str]], n: InOut[Node], read: list[str],
    i: int, j: int,
):
    {statement}


def main():
    pass
"
    );
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", &program) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Two places that each statement finds the same way twice, and that never hold each other.
#[test]
fn two_places_trade_their_values() {
    for statement in [
        "xs[i], xs[j] = xs[j], xs[i]",
        "xs[0], xs[-1] = xs[-1], xs[0]",
        "xs[i], xs[len(xs) - 1 - i] = xs[len(xs) - 1 - i], xs[i]",
        "xs[order[i]], xs[order[j]] = xs[order[j]], xs[order[i]]",
        "rows[i], n.left = n.left, rows[i]",
        "n.left, n.right = n.right, n.left",
        "n.kids[i].left, n.kids[j].right = n.kids[j].right, n.kids[i].left",
        "n.kids[n.left[0]], n.kids[j] = n.kids[j], n.kids[n.left[0]]",
    ] {
        assert_eq!(check(statement), "", "{statement}");
    }
}

/// Three places, where two equal indices would leave one value with two owners; an index that a
/// call or the swap itself may change; a place inside the other; two types; and a `dict`.
#[test]
fn anything_else_is_a_move_out_of_an_element() {
    for statement in [
        "xs[i], xs[j], xs[0] = xs[j], xs[0], xs[i]",
        "xs[pick(0)], xs[pick(1)] = xs[pick(1)], xs[pick(0)]",
        "rows[rows[0][0]], rows[1] = rows[1], rows[rows[0][0]]",
        "rows[0], rows[len(rows[0])] = rows[len(rows[0])], rows[0]",
        "n.kids[0], n.kids[0].kids[0] = n.kids[0].kids[0], n.kids[0]",
        "n.kids[n.left[0]].left, n.left = n.left, n.kids[n.left[0]].left",
        "xs[0], ys[0] = ys[0], xs[0]",
        "d[\"a\"], d[\"b\"] = d[\"b\"], d[\"a\"]",
        "xs[i], xs[j] = xs[i], xs[j]",
    ] {
        let report = check(statement);
        assert!(
            report.contains("so it cannot be moved out\n"),
            "{statement}: {report}"
        );
    }
}

/// A swap changes both places, so a borrowed list and one a loop goes over refuse it as they
/// refuse any other store.
#[test]
fn a_swap_changes_its_places() {
    assert_eq!(
        check("read[0], read[1] = read[1], read[0]"),
        "error: `read` is a read-only parameter, so it cannot be changed
  --> main.byn:16:5
   |
16 |     read[0], read[1] = read[1], read[0]
   |     ^^^^^^^ changed here
   = note: to change the caller's value, declare `read: InOut[list[str]]`; to change a copy, start with `work = read.copy()`

error: `read` is a read-only parameter, so it cannot be changed
  --> main.byn:16:14
   |
16 |     read[0], read[1] = read[1], read[0]
   |              ^^^^^^^ changed here
   = note: to change the caller's value, declare `read: InOut[list[str]]`; to change a copy, start with `work = read.copy()`"
    );
    assert_eq!(
        check("for x in xs:\n        xs[0], xs[1] = xs[1], xs[0]"),
        "error: `xs` cannot be changed while a loop goes over it
  --> main.byn:17:9
   |
17 |         xs[0], xs[1] = xs[1], xs[0]
   |         ^^^^^ changed here
  ::: main.byn:16:14
   |
16 |     for x in xs:
   |              -- the loop goes over `xs` here
   = note: loop over the indices instead: `for i in range(len(xs)):`

error: `xs` cannot be changed while a loop goes over it
  --> main.byn:17:16
   |
17 |         xs[0], xs[1] = xs[1], xs[0]
   |                ^^^^^ changed here
  ::: main.byn:16:14
   |
16 |     for x in xs:
   |              -- the loop goes over `xs` here
   = note: loop over the indices instead: `for i in range(len(xs)):`"
    );
}
