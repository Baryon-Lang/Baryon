//! A `case` guard that lends the `match` subject to a display, end to end through the type
//! checker (roadmap 1.9.1158, Neon's issue #1583). A guard's display is dropped when the guard
//! ends, before the next case reads the subject, so a guard that moved the subject into one
//! freed it under the later cases.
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

/// A `case` guard's display is dropped when the guard ends, before the next case reads the
/// subject, so a guard may not move the subject, or the variable it is part of, into one
/// (roadmap 1.9.1158, Neon's issue #1583). Before, a false guard freed the subject and the
/// later cases read freed memory. A copy field of a capture, which frees nothing, is allowed.
#[test]
fn a_case_guard_cannot_lend_the_match_subject() {
    let program = r#"class Node(Struct):
    value: i64
    next: Node | None


class Holder(Struct):
    n: Node | None


def take(n: Owned[Node | None]) -> bool:
    return False


def main() -> None:
    u: Node | None = Node(7, None)
    h = Holder(Node(8, None))
    match u:
        case Node(value=7) if len([u]) == 99:
            print("first")
        case Node(value=v):
            print("second:", v)
        case None:
            print("none")
    match h.n:
        case Node(value=8) if len([h]) == 99:
            print("first")
        case _:
            print("other")
    w: Node | None = Node(9, None)
    match w:
        case Node(value=9) as x if len([x.value]) == 1:
            print("lent a capture's copy field")
        case _:
            print("other")
"#;
    assert_eq!(
        check_one(program),
        "\
error: `u` is moved into a value a `case` guard holds, and the `match` reads it again
  --> main.byn:18:36
   |
18 |         case Node(value=7) if len([u]) == 99:
   |                                    ^ `u` is moved here
  ::: main.byn:17:11
   |
17 |     match u:
   |           - `u` is read by every later case
   = note: the guard's value is dropped when the guard ends, and `u` with it, before the next case reads `u`; give the guard a copy made before the `match`

error: `h` is moved into a value a `case` guard holds, and the `match` reads it again
  --> main.byn:25:36
   |
25 |         case Node(value=8) if len([h]) == 99:
   |                                    ^ `h` is moved here
  ::: main.byn:24:11
   |
24 |     match h.n:
   |           --- `h.n` is read by every later case
   = note: the guard's value is dropped when the guard ends, and `h` with it, before the next case reads `h.n`; give the guard a copy made before the `match`"
    );
}

/// A narrowed field moved takes its whole variable, so a guard that moves `opt.b` into a
/// display drops all of `opt`, the subject `opt.a` included (roadmap 1.9.1163, Neon's issue
/// #1591, a regression from 1.9.1158, which looked only at places that overlap the subject).
#[test]
fn a_case_guard_cannot_move_a_narrowed_field_beside_the_subject() {
    let program = r#"class Inner(Struct):
    tag: i64
    s: str


class Pair(Struct):
    a: Inner
    b: str
    next: Pair | None


def probe_narrowed_guard(opt: Owned[Pair | None]):
    if opt is not None:
        match opt.a:
            case Inner(tag=1) if len([opt.b]) == 0:
                print("first")
            case Inner(tag=1):
                print("second")
            case _:
                print("other")


def main():
    probe_narrowed_guard(Pair(Inner(1, "heap-allocated-inner-string"), "heap-b", None))
"#;
    assert_eq!(
        check_one(program),
        "\
error: `opt.b` is moved into a value a `case` guard holds, and the `match` reads it again
  --> main.byn:15:39
   |
15 |             case Inner(tag=1) if len([opt.b]) == 0:
   |                                       ^^^^^ `opt.b` is moved here
  ::: main.byn:14:15
   |
14 |         match opt.a:
   |               ----- `opt.a` is read by every later case
   = note: the guard's value is dropped when the guard ends, and all of `opt` with it, before the next case reads `opt.a`; give the guard a copy made before the `match`"
    );
}

/// A guard that moves the subject into a value outside every call, `(n, 1)[1] == 0`, drops it
/// when the guard ends too (roadmap 1.9.1164, Neon's issue #1592). Before, neither the
/// statement rule nor the guard check saw a move that no call makes.
#[test]
fn a_case_guard_cannot_move_the_subject_outside_a_call() {
    let program = r#"class Node(Struct):
    tag: i64
    name: str
    next: Node | None


def probe_subscript_guard(n: Owned[Node | None]):
    match n:
        case Node(tag=1) if (n, 1)[1] == 0:
            print("first")
        case Node(tag=1):
            print("second")
        case _:
            print("other")


def main():
    probe_subscript_guard(Node(1, "hello-world-long-string-heap-allocated", None))
"#;
    assert_eq!(
        check_one(program),
        "\
error: `n` is moved into a value a `case` guard holds, and the `match` reads it again
 --> main.byn:9:30
  |
9 |         case Node(tag=1) if (n, 1)[1] == 0:
  |                              ^ `n` is moved here
 ::: main.byn:8:11
  |
8 |     match n:
  |           - `n` is read by every later case
  = note: the guard's value is dropped when the guard ends, and `n` with it, before the next case reads `n`; give the guard a copy made before the `match`"
    );
}
