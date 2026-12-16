//! A variable moved into a list, tuple or dict display that an argument carries, end to end
//! through the type checker (roadmap 1.9.413, issue #1166, re-scan S41). The display goes where
//! its argument goes, so a call that receives it as `Owned` may free what it holds: the
//! exclusivity rules count the moved variable as that call's claim, beside the call's other
//! arguments and beside the rest of the statement. Before, both rules looked only at a call's
//! own arguments, and each form below read or stored through freed memory.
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

/// The declarations the programs below share, then `main` with `statement` in it.
fn program(statement: &str) -> String {
    format!(
        r#"
class Box(Struct):
    items: list[str]


class Cat(Struct):
    name: str


class Bag(Struct):
    rows: list[list[str]]


def eat(v: Owned[list[list[str]]]) -> str:
    return "e"


def eat_t(v: Owned[tuple[list[str], i64]]) -> str:
    return "t"


def eat_d(v: Owned[dict[str, list[str]]]) -> str:
    return "d"


def eat_bag(b: Owned[Bag]) -> str:
    return "b"


def look(v: list[list[str]]) -> str:
    return "l"


def add(a: str, b: str) -> str:
    return a + b


def both(a: str, v: Owned[list[str]]) -> i64:
    return len(a) + len(v)


def both_look(a: str, v: list[str]) -> i64:
    return len(a) + len(v)


def both_cats(a: str, v: Owned[list[list[Cat]]]) -> i64:
    return len(a) + len(v)


def rename(c: InOut[Cat]) -> i64:
    c.name = f"New{{2}}"
    return 0


def take(c: Owned[Cat], k: i64) -> i64:
    return k


def take_text(t: Owned[str], k: i64) -> i64:
    return k


def main() -> None:
    xs = [f"a{{1}}", f"b{{2}}"]
    ys = [f"y{{1}}"]
    s = f"s{{1}}"
    box = Box([f"p{{1}}"])
    cats = [Cat(f"Tom{{1}}")]
    cat = Cat(f"Tom{{1}}")
    c = len(s) > 0
    {statement}
"#
    )
}

/// A use beside a call that receives a display holding the variable is reported once, by the
/// statement rule, whatever holds the display and wherever the use stands.
#[test]
fn a_use_beside_a_display_a_call_takes_is_reported() {
    for (statement, variable) in [
        ("xs[0] = eat([xs])", "xs"),
        ("xs[0] += eat([xs])", "xs"),
        ("xs[0] = eat_t((xs, 1))", "xs"),
        ("xs[0] = eat_d({\"k\": xs})", "xs"),
        ("box.items[0] = eat([box.items])", "box.items"),
        ("print(xs[0] + eat([xs]))", "xs"),
        ("print(add(xs[1], eat([xs])))", "xs"),
        ("print(f\"{xs[0]} {eat([xs])}\")", "xs"),
        ("print(add(xs[0], eat([xs if c else ys])))", "xs"),
        ("print(add(xs[0], eat([xs] if c else [ys])))", "xs"),
        ("print(add(xs[0], eat_bag(Bag([xs]))))", "xs"),
        ("print(add(xs[0], eat(v=[xs])))", "xs"),
        ("print(add(xs[0], [xs].pop()[0]))", "xs"),
    ] {
        let report = check_one(&program(statement));
        let header = format!(
            "error: `{variable}` is moved by a call in this statement and is also used in it"
        );
        assert!(report.starts_with(&header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
}

/// An argument beside a display of the same variable in one call is reported by the one-call
/// rule, with the display's item as the place the call moves.
#[test]
fn an_argument_beside_a_display_of_it_in_one_call_is_reported() {
    let report = check_one(&program("print(both(s, [s]))"));
    assert_eq!(
        report,
        "error: `s` is moved by this call and also passed to it
  --> main.byn:70:16
   |
70 |     print(both(s, [s]))
   |                ^ `s` again
  ::: main.byn:70:20
   |
70 |     print(both(s, [s]))
   |                    - `s` is moved into this argument
   = note: a value this call moves cannot also be read through another argument; pass a copy: \
         `s.copy()`"
    );
    let report = check_one(&program("print(both_cats(cats[0].name, [cats]))"));
    assert!(
        report.starts_with("error: `cats` is moved by this call and also passed to it"),
        "{report}"
    );
    assert_eq!(report.matches("error:").count(), 1, "{report}");
}

/// A display passed read-only lives to the end of the statement, so its variable outlives every
/// use there; a copy, or a display built in a statement of its own, moves nothing the statement
/// uses.
#[test]
fn a_display_that_outlives_the_statement_checks_clean() {
    for statement in [
        "print(add(xs[0], look([xs])))",
        "print(both_look(s, [s]))",
        "print(add(xs[1], eat([xs.copy()])))",
        "v = eat([ys])\n    print(add(xs[0], v))",
        "print(take(cat, rename(cat)))",
    ] {
        assert_eq!(check_one(&program(statement)), "", "{statement}");
    }
}

/// A field passed `Owned` beside a call that changes its owner is reported (roadmap 1.9.414,
/// issue #1167): Python passes the field as it was, and here the field moves when the call
/// starts, after the change may have replaced it. The whole value is the same in both, so
/// `take(cat, rename(cat))` above checks clean.
#[test]
fn a_moved_field_beside_a_change_of_its_owner_is_reported() {
    let report = check_one(&program("print(take_text(cat.name, rename(cat)))"));
    assert!(
        report.starts_with(
            "error: `cat` is changed by a call in this statement and is also used in it"
        ),
        "{report}"
    );
    assert!(report.contains("`cat.name` is used here"), "{report}");
    assert_eq!(report.matches("error:").count(), 1, "{report}");
}

/// A struct called through a `__call__` that changes or consumes it, `acc(7)`, changes or moves
/// the callee itself, so a use of it beside the call is reported (roadmap 1.9.415, issue #1168,
/// re-scan S43). The rule now takes every claim from what the checker recorded as changed or
/// moved, not from the shapes of the call's arguments, so a callee claims as a receiver does.
#[test]
fn a_called_struct_that_changes_itself_claims_like_a_receiver() {
    let shared = r#"
class Acc(Struct):
    items: list[i64]
    label: str

    def __call__(self: InOut[Self], k: i64) -> i64:
        self.items = [k]
        return k


class Once(Struct):
    label: str

    def __call__(self: Owned[Self], k: i64) -> i64:
        return k


class Hold(Struct):
    acc: Acc


def join(a: str, n: i64) -> str:
    return f"{a} {n}"


def main() -> None:
    acc = Acc([1, 2, 3], f"start{0}")
    once = Once(f"start{0}")
    h = Hold(Acc([1, 2, 3], f"start{0}"))
"#;
    for (statement, variable, past) in [
        ("print(acc.items[2] + acc(7))", "acc", "changed"),
        ("acc.items[2] = acc(7)", "acc", "changed"),
        ("print(join(acc.label, acc(7)))", "acc", "changed"),
        ("print(join(once.label, once(7)))", "once", "moved"),
        ("print(h.acc.items[2] + h.acc(7))", "h.acc", "changed"),
    ] {
        let report = check_one(&format!("{shared}    {statement}\n"));
        let header = format!(
            "error: `{variable}` is {past} by a call in this statement and is also used in it"
        );
        assert!(report.starts_with(&header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
    assert_eq!(
        check_one(&format!(
            "{shared}    n = acc(7)\n    print(acc.items[0] + n)\n"
        )),
        ""
    );
}

/// A value moved by the statement itself, outside every call, claims the place its target
/// stores into, `n.kids = [n]`, which would hold the value it is part of; a key read from it,
/// `d[cat.name] = cat`, is read before the store and checks clean. A read-only display beside an
/// argument the call changes is reported, and one holding a conditional claims nothing.
#[test]
fn a_statement_move_and_a_read_only_display_are_checked() {
    let shared = r#"
class Node(Struct):
    name: str
    kids: list[Node]


class Cat(Struct):
    name: str


def push_and_look(xs: InOut[list[i64]], v: list[list[i64]]) -> i64:
    xs.append(1)
    return len(v)


def look(v: list[str]) -> i64:
    return len(v)


def main() -> None:
    n = Node(f"root{1}", [])
    d: dict[str, Cat] = {}
    cat = Cat(f"Tom{1}")
    xs = [1, 2, 3]
    s = f"Tom{1}"
    spare = f"Kit{1}"
    flag = len(s) > 0
"#;
    assert_eq!(
        check_one(&format!("{shared}    n.kids = [n]\n")),
        "error: `n` is moved into the value and is also where it is stored
  --> main.byn:27:5
   |
27 |     n.kids = [n]
   |     ^^^^^^ `n.kids` is stored into here
  ::: main.byn:27:15
   |
27 |     n.kids = [n]
   |               - `n` is moved here
   = note: a value cannot hold itself; store a copy: `n.copy()`"
    );
    let report = check_one(&format!("{shared}    print(push_and_look(xs, [xs]))\n"));
    assert!(
        report.starts_with("error: `xs` is changed by this call and also passed to it"),
        "{report}"
    );
    for statement in [
        "d[cat.name] = cat",
        "print(len(s), look([s if flag else spare]))",
    ] {
        assert_eq!(
            check_one(&format!("{shared}    {statement}\n")),
            "",
            "{statement}"
        );
    }
}

/// A display passed read-only holds what it moved to the end of the statement, so a change to
/// that value anywhere in the statement is reported, also by the call around the display
/// (roadmap 1.9.417, issue #1172, re-scan S44): `xs.append(len_of([xs]))` grew the list the
/// display still held, which then freed it again. Reads beside the display stay clean. A
/// built-in that only reads, such as `len`, lends its display the same way (roadmap 1.9.420).
#[test]
fn a_change_to_what_a_read_only_display_holds_is_reported() {
    let shared = r#"
class Cat(Struct):
    name: str


def len_of(v: list[list[i64]]) -> i64:
    return len(v)


def name_len(v: list[Cat]) -> i64:
    return len(v)


def text_len(v: list[str]) -> i64:
    return len(v)


def grow(xs: InOut[list[i64]], k: i64) -> i64:
    xs.append(k)
    return k


def rename_to(c: InOut[Cat], k: i64) -> i64:
    c.name = f"New{k}"
    return k


def add_text(s: InOut[str], k: i64) -> i64:
    s += f"{k}"
    return k


def join(s: str, k: i64) -> str:
    return f"{s}{k}"


def add(a: i64, b: i64) -> i64:
    return a + b


def main() -> None:
    xs = [1, 2, 3]
    ys = [4]
    s = f"s{1}"
    cat = Cat(f"Tom{1}")
    c = len(s) > 0
"#;
    assert_eq!(
        check_one(&format!("{shared}    xs.append(len_of([xs]))\n")),
        "error: `xs` is changed in this statement while a value made from it is held
  --> main.byn:46:5
   |
46 |     xs.append(len_of([xs]))
   |     ^^ `xs` is changed here
  ::: main.byn:46:23
   |
46 |     xs.append(len_of([xs]))
   |                       -- `xs` is moved into a value held to the end of the statement
   = note: the change would replace what that value still holds; compute it in a statement of \
         its own: `value = len_of([xs])`"
    );
    for (statement, variable) in [
        ("print(grow(xs, len_of([xs])))", "xs"),
        ("print(rename_to(cat, name_len([cat])))", "cat"),
        ("print(add_text(s, text_len([s])))", "s"),
        ("print(grow(xs, len_of([xs if c else ys])))", "xs"),
        ("cat.name = f\"N{name_len([cat])}\"", "cat.name"),
        ("xs.append(len([xs]))", "xs"),
    ] {
        let report = check_one(&format!("{shared}    {statement}\n"));
        let header = format!(
            "error: `{variable}` is changed in this statement while a value made from it is held"
        );
        assert!(report.starts_with(&header), "{statement}: {report}");
        assert_eq!(report.matches("error:").count(), 1, "{statement}: {report}");
    }
    for statement in [
        "print(join(s, text_len([s])))",
        "print(len(xs), len([xs, ys]))",
        "print(xs[2] + len([xs]))",
        "xs[0] = len_of([xs])",
        "print(add(xs[2], len_of([xs])))",
        "print(grow(xs, len_of([xs.copy()])))",
    ] {
        assert_eq!(
            check_one(&format!("{shared}    {statement}\n")),
            "",
            "{statement}"
        );
    }
}

/// Binding a plain name again from a value made from a display of it checks clean, in an
/// assignment, a tuple target and a `for` target: the display reads the old value before the
/// name is bound to the new one (roadmap 1.9.422, issue #1178, re-scan R1). An augmented
/// assignment changes the old value in place, so it stays refused.
#[test]
fn binding_a_name_again_from_a_display_of_it_checks_clean() {
    let shared = r#"
def longest(v: list[str]) -> str:
    return v[len(v) - 1].copy()


def merge(v: list[list[i64]]) -> list[i64]:
    return v[0].copy()


def swap(v: list[str]) -> tuple[str, str]:
    return (v[1].copy(), v[0].copy())


def main() -> None:
    best = f"Tom{1}"
    name = f"Jerry{2}"
    xs = [1, 2]
    ys = [3]
"#;
    for statement in [
        "best = longest([best, name])",
        "best = \", \".join([best, name])",
        "xs = merge([xs, ys])",
        "best, name = swap([best, name])",
        "for best in [longest([best, name])]:\n        print(best)",
    ] {
        assert_eq!(
            check_one(&format!("{shared}    {statement}\n")),
            "",
            "{statement}"
        );
    }
    let report = check_one(&format!("{shared}    best += longest([best, name])\n"));
    assert!(
        report.starts_with(
            "error: `best` is changed in this statement while a value made from it is held"
        ),
        "{report}"
    );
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
