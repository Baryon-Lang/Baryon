//! A conditional expression that is only lent, `print(a if test else b)`, lends the branch that
//! runs in place (roadmap 1.7.53): what it may lend, and what is refused because the lent value
//! would change or lose a part while it is read. The ownership sweep and
//! `build/lent_conditionals.rs` run the forms that build.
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

/// The types and functions both programs use.
const PRELUDE: &str = r#"class Log(Struct):
    path: str

    def __del__(self: InOut[Self]):
        print("closed", self.path)


class Row(Struct):
    x: f64


class Item(Struct):
    name: str
    log: Log


def log(path: str) -> Log:
    return Log(path + ".log")


def items() -> list[Item]:
    return [Item("a" + "b", log("c"))]


def names() -> list[str]:
    return ["a" + "b"]


def frame() -> DataFrame[Row]:
    made: DataFrame[Row] = DataFrame({"x": Array([1.0, 2.0])})
    return made


def show(text: str):
    print(text)


def show_log(value: Log):
    print(value.path)


"#;

/// An element of a new list or dict, a field of one, a field of a class with `__del__`, on either
/// branch, nested, in an f-string and as a method's receiver. The list, dict or struct that holds
/// the part frees it when the statement ends (roadmap 1.9.1430, Neon's issue #2283).
#[test]
fn a_conditional_lends_a_part_of_a_temporary() {
    let program = format!(
        "{PRELUDE}{}",
        r#"def main():
    ok = len(names()) > 0
    show(items()[0].name if ok else "")
    show("" if ok else names()[0])
    show({"k": "a" + "b"}["k"] if ok else (["a" + "b"][0] if ok else ""))
    show(log("d").path if ok else "")
    show((names(), 1)[0][0].upper() if ok else (names() if ok else names())[0])
    print(f"{names()[0] if ok else ''}", (names()[0] if ok else "").upper())
    show_log(items()[0].log if ok else log("e"))
    print([frame()][0].x if ok else Array([1.0]))
"#
    );
    assert_eq!(check_one(&program), "");
}

/// A copy, an element taken out with `pop`, a slice or a character of a `str`, an item of a tuple,
/// a field or a frame's column that moves out of its owner and an element of a text array are new
/// values.
#[test]
fn a_conditional_lends_a_new_value() {
    let program = format!(
        "{PRELUDE}{}",
        r#"def main():
    ok = len(names()) > 0
    show(names()[0].copy() if ok else "")
    show(names().pop() if ok else names()[0].upper())
    show(names()[0][0:1] if ok else names()[0][0])
    show((names(), "x" + "y")[1] if ok else "")
    show(items().pop().name if ok else "")
    show(Array(names())[0] if ok else "")
    print(len(names()[0]) if ok else 0)
    print(frame().x if ok else frame()["x"])
    show_log(items().pop().log if ok else log("e"))
"#
    );
    assert_eq!(check_one(&program), "");
}

/// The first line of each error in `program`, after the prelude, with the line it points at.
fn errors(program: &str) -> String {
    let before = PRELUDE.lines().count();
    let report = check_one(&format!("{PRELUDE}{program}"));
    let mut found = Vec::new();
    for error in report.split("\n\n") {
        let mut lines = error.lines();
        let (message, place) = (lines.next(), lines.next());
        let line = place
            .and_then(|place| place.split(':').nth(1))
            .and_then(|line| line.parse::<usize>().ok())
            .map_or(0, |line| line - before);
        found.push(format!("{line}: {}", message.unwrap_or_default()));
    }
    found.join("\n")
}

/// A lent value is only read: storing into a part of it, passing one as `InOut` and moving one out
/// are errors, whose note gives the form to write.
#[test]
fn a_conditional_lends_nothing_to_change_or_move() {
    let program = r#"def grow(names: InOut[list[str]]):
    names.append("x")


def main():
    one, two = items(), items()
    ok = len(one) > 1
    (one if ok else two)[0].name = "z"
    (one[0] if ok else two[0]).name = "z"
    lists = [names(), names()]
    grow((lists if ok else lists)[0])
    a, b = log("a"), log("b")
    c, d = Item("c", a), Item("d", b)
    kept = (c if ok else d).name
    print(kept)
"#;
    assert_eq!(
        errors(program),
        "\
8: error: a conditional expression cannot lend `one` here yet
9: error: a conditional expression cannot lend `one[0]` here yet
11: error: a conditional expression cannot lend `lists` here yet
14: error: a conditional expression cannot lend `c` here yet"
    );
    let shown = check_one(
        "def main():\n    xs, ys = [1], [2]\n    (xs if len(xs) > 1 else ys)[0] = 3\n    print(xs, ys)\n",
    );
    assert_eq!(
        shown,
        "\
error: a conditional expression cannot lend `xs` here yet
 --> main.byn:3:6
  |
3 |     (xs if len(xs) > 1 else ys)[0] = 3
  |      ^^ changed or moved through the conditional
  = note: choose with an `if` statement and use `xs` itself"
    );
}

/// A conditional may lend either branch, so whatever would be refused beside one of the branches is
/// refused beside the conditional, a part of it included: a call that changes or moves the same
/// variable, a call in the statement that does, and a loop's body.
#[test]
fn a_lent_branch_is_not_changed_while_it_is_read() {
    let program = r#"def push(names: InOut[list[str]], name: str):
    names.append(name.copy())


def eat(name: Owned[str]) -> int:
    return len(name)


def main():
    one, two = names(), names()
    ok = len(one) > 0
    push(one, (one if ok else two)[0])
    push(one, two[0] if ok else (one if ok else two)[0])
    print((one if ok else two)[0], one.pop())
    word = names().pop()
    print(word if ok else "", eat(word))
    for name in one if ok else two:
        one.append(name.copy())
    for index, name in enumerate(one if ok else two):
        two.append(f"{index}{name}")
    pair = (names(), names())
    for name in (pair if ok else pair)[0]:
        pair[0].append(name.copy())
"#;
    assert_eq!(
        errors(program),
        "\
12: error: `one` is changed by this call and also passed to it
13: error: `one` is changed by this call and also passed to it
14: error: `one` is changed by a call in this statement and is also used in it
16: error: `word` is moved by a call in this statement and is also used in it
18: error: `one` cannot be changed while a loop goes over it
20: error: `two` cannot be changed while a loop goes over it
23: error: `(pair if ok else pair)[0]` cannot be changed while a loop goes over it"
    );
}

/// `reshape` needs an array known to lie in one row-major block, so a conditional may be reshaped
/// only where each of its branches may.
#[test]
fn a_conditional_is_reshaped_only_where_each_branch_may_be() {
    let program = r"def look(a: Array[f64, 1], ok: bool):
    b = Array([1.0, 2.0])
    print((b if ok else a * 2.0).reshape(2, 1))
    print((b if ok else a).reshape(2, 1))
";
    assert_eq!(
        errors(program),
        "4: error: `reshape` of a slice, a parameter or a field is not built yet"
    );
}
