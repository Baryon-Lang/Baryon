//! A variable a `None` check has narrowed, passed as an `InOut` argument (roadmap 1.9.313,
//! issue #1045, found by the 0.4.0 pre-tag re-scan as R20 and S22). The function may store
//! `None` in it, so the caller could not go on taking it for what the check showed: after
//! `if pet is not None: clear(pet)`, reading `pet` as a `Cat | Dog` read a member that was not
//! there. A union with `None` is refused as an `InOut` argument where it is narrowed, as a
//! plain `T | None` always was, and any `InOut` call forgets what was known about its argument.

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

/// The union and the plain optional, narrowed by `is not None`, are both refused, with a note
/// that says why; the variable is unchecked after the call, so the read after it is reported
/// too. Passed where it is not narrowed, and checked after, the union is clean.
#[test]
fn a_narrowed_variable_is_not_an_in_out_argument() {
    let program = r#"
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


def clear(pet: InOut[Cat | Dog | None]):
    pet = None


def clear_number(x: InOut[f64 | None]):
    x = None


def show(pet: Cat | Dog):
    pass


def main():
    pet: Cat | Dog | None = Cat("a")
    if pet is not None:
        clear(pet)
        show(pet)
    x: f64 | None = 1.5
    if x is not None:
        clear_number(x)
    kept: Cat | Dog | None = Dog("b")
    clear(kept)
    if kept is not None:
        show(kept)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `pet` is changed by the call, so it must have type `Cat | Dog | None`, found `Cat | Dog`
  --> main.byn:24:15
   |
24 |         clear(pet)
   |               ^^^ type `Cat | Dog`
   = note: a check narrowed `pet` to `Cat | Dog`, and the function may give it any `Cat | Dog | None`; pass it where it is not narrowed, and check it after the call

error: `pet` has type `Cat | Dog`, found `Cat | Dog | None`
  --> main.byn:25:14
   |
25 |         show(pet)
   |              ^^^ type `Cat | Dog | None`

error: `x` is changed by the call, so it must have type `f64 | None`, found `f64`
  --> main.byn:28:22
   |
28 |         clear_number(x)
   |                      ^ type `f64`
   = note: a check narrowed `x` to `f64`, and the function may give it any `f64 | None`; pass it where it is not narrowed, and check it after the call"
    );
}

/// Every way a union narrows, and every way an `InOut` argument is passed, is refused the same
/// way, in source order: assignment of a member, an early return, the cases after `case None:`
/// with a keyword argument, a `while` body through a `Callable` value, and a method's argument.
#[test]
fn every_narrowing_and_every_call_form_is_refused() {
    let program = r#"
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


class Keeper(Struct):
    count: i64

    def drop(self: InOut[Self], pet: InOut[Cat | Dog | None]):
        pet = None


def clear(pet: InOut[Cat | Dog | None]):
    pet = None


def early(pet: InOut[Cat | Dog | None]):
    if pet is None:
        return
    clear(pet)


def main():
    a: Cat | Dog | None = None
    a = Cat("a")
    clear(a)
    b: Cat | Dog | None = Dog("b")
    match b:
        case None:
            pass
        case _:
            clear(pet=b)
    c: Cat | Dog | None = Dog("c")
    while c is not None:
        f = clear
        f(c)
    d: Cat | Dog | None = Dog("d")
    k = Keeper(0)
    if d is not None:
        k.drop(d)
"#;
    let errors = check_one(program);
    let refused: Vec<&str> = errors
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    let changed = "error: `pet` is changed by the call, so it must have type `Cat | Dog | None`, \
                   found `Cat | Dog`";
    let called = "error: `argument 1` is changed by the call, so it must have type \
                  `Cat | Dog | None`, found `Cat | Dog`";
    assert_eq!(refused, [changed, changed, changed, called, changed]);
}
