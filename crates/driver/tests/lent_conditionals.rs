//! A conditional expression that is only lent and has a branch reading a part of a temporary,
//! which the temporary's owner frees too (roadmap 1.9.1430, Neon's issue #2283). `moves.rs` has
//! the same error for a branch that names a variable, and the ownership sweep runs the forms that
//! build.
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
/// branch, nested, in an f-string and as a method's receiver. Each was freed by the conditional's
/// temporary and again by the list, dict or struct that held it. A value with no `copy` method gets
/// no hint to copy it.
#[test]
fn a_conditional_cannot_lend_a_part_of_a_temporary() {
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
    assert_eq!(
        check_one(&program),
        r#"error: a conditional expression cannot lend `items()[0].name` yet
  --> main.byn:44:10
   |
44 |     show(items()[0].name if ok else "")
   |          ^^^^^^^^^^^^^^^ freed with the conditional's value
   = note: lend a copy, `items()[0].name.copy()`, or choose with an `if` statement and pass `items()[0].name` itself

error: a conditional expression cannot lend `names()[0]` yet
  --> main.byn:45:24
   |
45 |     show("" if ok else names()[0])
   |                        ^^^^^^^^^^ freed with the conditional's value
   = note: lend a copy, `names()[0].copy()`, or choose with an `if` statement and pass `names()[0]` itself

error: a conditional expression cannot lend `{"k": "a" + "b"}["k"]` yet
  --> main.byn:46:10
   |
46 |     show({"k": "a" + "b"}["k"] if ok else (["a" + "b"][0] if ok else ""))
   |          ^^^^^^^^^^^^^^^^^^^^^ freed with the conditional's value
   = note: lend a copy, `{"k": "a" + "b"}["k"].copy()`, or choose with an `if` statement and pass `{"k": "a" + "b"}["k"]` itself

error: a conditional expression cannot lend `log("d").path` yet
  --> main.byn:47:10
   |
47 |     show(log("d").path if ok else "")
   |          ^^^^^^^^^^^^^ freed with the conditional's value
   = note: lend a copy, `log("d").path.copy()`, or choose with an `if` statement and pass `log("d").path` itself

error: a conditional expression cannot lend `(names() if ok else names())[0]` yet
  --> main.byn:48:48
   |
48 |     show((names(), 1)[0][0].upper() if ok else (names() if ok else names())[0])
   |                                                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ freed with the conditional's value
   = note: lend a copy, `(names() if ok else names())[0].copy()`, or choose with an `if` statement and pass `(names() if ok else names())[0]` itself

error: a conditional expression cannot lend `names()[0]` yet
  --> main.byn:49:14
   |
49 |     print(f"{names()[0] if ok else ''}", (names()[0] if ok else "").upper())
   |              ^^^^^^^^^^ freed with the conditional's value
   = note: lend a copy, `names()[0].copy()`, or choose with an `if` statement and pass `names()[0]` itself

error: a conditional expression cannot lend `names()[0]` yet
  --> main.byn:49:43
   |
49 |     print(f"{names()[0] if ok else ''}", (names()[0] if ok else "").upper())
   |                                           ^^^^^^^^^^ freed with the conditional's value
   = note: lend a copy, `names()[0].copy()`, or choose with an `if` statement and pass `names()[0]` itself

error: a conditional expression cannot lend `items()[0].log` yet
  --> main.byn:50:14
   |
50 |     show_log(items()[0].log if ok else log("e"))
   |              ^^^^^^^^^^^^^^ freed with the conditional's value
   = note: choose with an `if` statement and pass `items()[0].log` itself

error: a conditional expression cannot lend `[frame()][0].x` yet
  --> main.byn:51:11
   |
51 |     print([frame()][0].x if ok else Array([1.0]))
   |           ^^^^^^^^^^^^^^ freed with the conditional's value
   = note: lend a copy, `[frame()][0].x.copy()`, or choose with an `if` statement and pass `[frame()][0].x` itself"#
    );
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
