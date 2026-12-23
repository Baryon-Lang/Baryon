//! The words of errors where an earlier message named the wrong cause, advised code that does
//! not build, or promised a feature as coming: found by the pre-tag re-scans as note 3 of issue
//! #1130 (roadmap 1.9.384), R31 (1.9.387), R33 (1.9.389) and R35 with note N8 (1.9.393), and
//! by Neon as issue #1355 (1.9.897).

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

/// The first line of each error in `rendered`.
fn errors(rendered: &str) -> Vec<&str> {
    rendered
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect()
}

/// After its `match`, a borrowing capture's name used by a loop, an assignment or a change is
/// refused as a capture used outside its `case`, which is the limit; before, the error said
/// the name still borrowed part of the subject, a borrow the `match` had already ended.
#[test]
fn a_capture_name_reused_after_its_match_names_the_limit() {
    let program = r"
class Holder(Struct):
    wide: list[i64]


def looped(holder: Holder) -> None:
    match holder.wide:
        case x:
            print(len(x))
    for x in [[1], [2, 3]]:
        print(len(x))


def assigned(holder: Holder) -> None:
    match holder.wide:
        case x:
            print(len(x))
    x = [5]
    print(len(x))


def changed(holder: Holder) -> None:
    match holder.wide:
        case x:
            print(len(x))
    x.append(4)
";
    let outside = "error: `x` is a capture that borrows part of its `match` subject; using it \
                   outside its `case` is not built yet";
    let rendered = check_one(program);
    assert_eq!(errors(&rendered), [outside, outside, outside], "{rendered}");
    assert!(!rendered.contains("so it cannot be"), "{rendered}");
}

/// A `match` on two instantiations of a generic struct that misses one advises `case _:`
/// alone: `case Pair[str]():` is not a pattern, and only an alias names one instantiation.
#[test]
fn a_missed_instantiation_of_a_generic_struct_advises_a_wildcard() {
    let program = r"
class Pair[T](Struct):
    a: T
    b: T


PI = Pair[i64]


def f(q: Pair[i64] | Pair[str]) -> i64:
    match q:
        case PI(a=x):
            return 1
    return 0
";
    assert_eq!(
        check_one(program),
        "\
error: this `match` does not handle `Pair[str]()`
  --> main.byn:10:11
   |
10 |     match q:
   |           ^ not every value is handled
   = note: add `case _:` for every value not matched yet; a `case` with an `if` guard may not \
match, so it does not count"
    );
}

/// A generic struct's plain name on a union of two of its instantiations is refused, since its
/// captures would have a type for each, and the advice names one with an alias (roadmap 1.7.30).
#[test]
fn a_plain_name_on_two_instantiations_advises_an_alias() {
    let program = r"
class Pair[T](Struct):
    a: T
    b: T


def f(q: Pair[i64] | Pair[str]) -> i64:
    match q:
        case Pair(a=x):
            return 1
        case _:
            return 0
";
    assert_eq!(
        check_one(program),
        "\
error: `Pair` names both `Pair[i64]` and `Pair[str]` in this union
 --> main.byn:8:14
  |
8 |         case Pair(a=x):
  |              ^^^^^^^^^ which one is not said
  = note: name one with an alias at the top of the file, `Name = Pair[i64]`, and match \
`case Name(...):`"
    );
}

/// A capture of a union of structs has no `.copy()`, so the advice for one used after its
/// `match` is to read its parts inside the case.
#[test]
fn a_union_capture_is_not_advised_to_copy() {
    let program = r"
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


def after(h: Cat | Dog) -> None:
    match h:
        case who:
            pass
    print(who)
";
    let rendered = check_one(program);
    assert!(
        rendered.contains(
            "read the parts you need inside the case, as `who.copy()` is not built for \
             `Cat | Dog`"
        ),
        "{rendered}"
    );
    assert!(!rendered.contains("kept = who.copy()"), "{rendered}");
}

/// `len` of a value that is never a sequence is a check error, as Python's `TypeError`;
/// before, `check` passed and `build` said lowering did not handle it yet.
#[test]
fn len_of_a_value_with_no_length_is_reported() {
    let program = r"
class Cat(Struct):
    name: str


def count(n: i64, x: f64, cat: Cat) -> i64:
    return len(n) + len(x) + len(cat)
";
    let rendered = check_one(program);
    assert_eq!(
        errors(&rendered),
        [
            "error: a value of type `i64` has no length",
            "error: a value of type `f64` has no length",
            "error: a value of type `Cat` has no length",
        ],
        "{rendered}"
    );
}

/// `case PS() as w:` through an alias that writes its type arguments gives `w` that member's
/// type, `Pair[str]`, not the first member named `Pair`: `w.a + 1` is the error a `str` plus a
/// number is, where `check` accepted it before.
#[test]
fn an_alias_pattern_binds_the_member_it_names() {
    let program = r"
class Pair[T](Struct):
    a: T
    b: T


PS = Pair[str]


def f(q: Pair[i64] | Pair[str]) -> i64:
    match q:
        case PS() as w:
            return w.a + 1
        case _:
            return 0
";
    let rendered = check_one(program);
    assert!(rendered.contains("main.byn:12:20"), "{rendered}");
    assert_eq!(errors(&rendered).len(), 1, "{rendered}");
}

/// A class's name without a call, `Gate` for `Gate()`, is an error where it is written, whatever
/// type is expected there; the check took it for any type and the build then stopped (issue #2217).
#[test]
fn a_class_not_called_is_no_value() {
    let program = r"class Gate(Struct):
    width: int = 3


class Color(Enum):
    RED = 1


def area(width: int) -> int:
    return width * 2


def main():
    print(area(Gate))
    paint = Color
";
    assert_eq!(
        check_one(program),
        "\
error: the class `Gate` cannot be used as a value yet
  --> main.byn:14:16
   |
14 |     print(area(Gate))
   |                ^^^^ a class, not called
   = note: call it to build a value: `Gate(...)`

error: the class `Color` cannot be used as a value yet
  --> main.byn:15:13
   |
15 |     paint = Color
   |             ^^^^^ a class, not called
   = note: name one of its members: `Color.NAME`"
    );
}

/// A generic class given type arguments but not called, `mk = Box[f64]`, is an error that says
/// to call it or name the type (roadmap 1.9.897, Neon's issue #1355): the checker gave it no
/// type, and lowering stopped on it with an error about indexing strings. An alias and a call
/// still check.
#[test]
fn a_generic_class_with_type_arguments_is_no_value() {
    let program = r"class Box[V](Struct):
    v: V


FBox = Box[f64]


def main():
    mk = Box[f64]
    b = FBox(2.0)
    c = Box[f64](3.0)
    print(b.v, c.v)
";
    assert_eq!(
        check_one(program),
        "\
error: the class `Box[f64]` cannot be used as a value yet
 --> main.byn:9:10
  |
9 |     mk = Box[f64]
  |          ^^^^^^^^ a class, not called
  = note: call it where the value is made, `Box[f64](...)`, or name the type at module level, `Alias = Box[f64]`, and call that"
    );
}
