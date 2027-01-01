//! Enums and `match`, end to end: patterns checked against the subject, captures bound, and
//! every value of the subject handled, through every stage up to the type checker.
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

/// Every member listed, `|` alternatives, a wildcard after literals, `True` and `False`, `None`
/// with a capture, and a tuple of an enum and a `bool` taken apart.
#[test]
fn exhaustive_matches_check_clean() {
    let program = r"
class Boundary(Enum):
    PERIODIC = 1
    REFLECTING = 2
    ABSORBING = 3


def wrap(boundary: Boundary, index: i64, n: i64, flag: bool, limit: f64 | None) -> f64:
    match boundary:
        case Boundary.PERIODIC:
            index = index % n
        case Boundary.REFLECTING | Boundary.ABSORBING:
            index = min(index, n - 1)
    match index:
        case 0 | 1:
            index = 2
        case other:
            index = other
    match flag:
        case True:
            index += 1
        case False:
            index -= 1
    match (boundary, flag):
        case (Boundary.PERIODIC, _):
            index = 0
        case (_, True):
            index = 1
        case (_, False):
            index = 2
    match limit:
        case None:
            return 0.0
        case value:
            return value + f64(index)
";
    assert_eq!(check_one(program), "");
}

/// A missing member, a guard that does not count, a pattern of the wrong type, a tuple of the
/// wrong length, a class pattern, and ordering enum members.
#[test]
fn match_mistakes_are_reported() {
    let program = r"
class Boundary(Enum):
    PERIODIC = 1
    REFLECTING = 2
    ABSORBING = 3


def wrap(boundary: Boundary, index: i64, pair: tuple[i64, bool]) -> i64:
    match boundary:
        case Boundary.PERIODIC | Boundary.REFLECTING:
            return 0
    match index:
        case 0:
            return 1
        case n if n > 0:
            return n
    match index:
        case 'zero':
            return 2
        case (a, b):
            return a
        case Boundary(x=1):
            return 3
        case _:
            return 4
    match pair:
        case (_, True):
            return 5
    if boundary < Boundary.ABSORBING:
        return 6
    return 7
";
    assert_eq!(
        check_one(program),
        "\
error: this `match` does not handle `Boundary.ABSORBING`
 --> main.byn:8:11
  |
8 |     match boundary:
  |           ^^^^^^^^ not every value is handled
  = note: add `case Boundary.ABSORBING:`, or `case _:` for every value not matched yet; a `case` with an `if` guard may not match, so it does not count

error: this `match` does not handle every value of type `i64`
  --> main.byn:11:11
   |
11 |     match index:
   |           ^^^^^ not every value is handled
   = note: add `case _:` at the end; a `case` with an `if` guard may not match, so it does not count

error: a pattern of type `str` cannot match a value of type `i64`
  --> main.byn:17:14
   |
17 |         case 'zero':
   |              ^^^^^^ does not match the subject

error: a tuple pattern of 2 items cannot match a value of type `i64`
  --> main.byn:19:14
   |
19 |         case (a, b):
   |              ^^^^^^ does not match the subject

error: `Boundary` is not a struct
  --> main.byn:21:14
   |
21 |         case Boundary(x=1):
   |              ^^^^^^^^ expected a struct
   = note: a class pattern names a struct or an error type, such as `case Dirichlet(value=v):`

error: this `match` does not handle `(_, False)`
  --> main.byn:25:11
   |
25 |     match pair:
   |           ^^^^ not every value is handled
   = note: add `case (_, False):`, or `case _:` for every value not matched yet; a `case` with an `if` guard may not match, so it does not count

error: `<` cannot order `Boundary` values
  --> main.byn:28:16
   |
28 |     if boundary < Boundary.ABSORBING:
   |                ^^^^^^^^^^^^^^^^^^^^^ no order
   = note: enum members are compared with `==` and `!=`"
    );
}

/// A capture that is not a copy type borrows its part of a read-only subject (decision 0032,
/// roadmap 1.9.50), so it cannot be moved or changed; a copy can. Before, `return m` passed the
/// checker, which would have freed the caller's array twice.
#[test]
fn captures_of_a_borrowed_subject_cannot_be_moved_or_changed() {
    let program = r"
def take(mask: Array[bool, 1] | None) -> Array[bool, 1] | None:
    match mask:
        case None:
            return None
        case m:
            return m


def clear(names: list[str] | None) -> list[str]:
    match names:
        case None:
            return []
        case kept:
            kept.append('x')
            return kept.copy()
";
    assert_eq!(
        check_one(program),
        "\
error: `m` borrows part of `mask`, so it cannot be moved
 --> main.byn:6:20
  |
6 |             return m
  |                    ^ moved here
  = note: a capture borrows from its subject (decision 0032); work on a copy: `m.copy()`

error: `kept` borrows part of `names`, so it cannot be changed
  --> main.byn:14:13
   |
14 |             kept.append('x')
   |             ^^^^ changed here
   = note: a capture borrows from its subject (decision 0032); work on a copy: \
`kept.copy()`; a change \
     to the copy stays in `names` only if it is put back there after the `match`"
    );
}

/// A capture name bound again in a later `case` of the same `match` binds afresh, as Python's
/// does (roadmap 1.9.328): the earlier capture's borrow of the subject ends there. A `str`
/// field captured as `n` in two cases was refused, "`n` borrows part of `v`, so it cannot be
/// changed".
#[test]
fn a_capture_name_can_be_bound_again_in_a_later_case() {
    let program = r#"
class Cat(Struct):
    name: str
    lives: i64


class Dog(Struct):
    name: str


def one(v: Cat) -> str:
    match v:
        case Cat(name=n, lives=1):
            return "one life " + n
        case Cat(name=n):
            return "many " + n


def pet(v: Cat | Dog) -> str:
    match v:
        case Cat(name=n):
            return "cat " + n
        case Dog(name=n):
            return "dog " + n
"#;
    assert_eq!(check_one(program), "");
}

/// A capture of a part of a borrowed subject that is not a copy type is not stored in its
/// variable (roadmap 1.9.329, memory-unsafe before): read after the `match`, `n` was a variable
/// nothing had assigned, and a value assigned before the `match` was still there after it. Any
/// use of the name outside the cases that capture it is refused, at the first such use.
#[test]
fn a_borrowing_capture_is_used_only_in_its_case() {
    let program = r#"
class Cat(Struct):
    name: str


def after(c: Cat):
    match c:
        case Cat(name=n):
            pass
    print("after", n)


def before(text: str):
    label = "old"
    match text:
        case label:
            print(label)
    print(label)


def number(value: f64) -> f64:
    kept = 1.5
    match value:
        case kept:
            pass
    return kept
"#;
    assert_eq!(
        check_one(program),
        "\
error: `n` is a capture that borrows part of its `match` subject; using it outside its `case` is not built yet
 --> main.byn:9:20
  |
9 |     print(\"after\", n)
  |                    ^ used outside the case
  = note: a capture of a part that is not a copy type names that part in place for its case (decision 0032) and is not stored in the variable yet; give the capture a name of its own, and keep a copy to use after the `match`: `kept = n.copy()`

error: `label` is a capture that borrows part of its `match` subject; using it outside its `case` is not built yet
  --> main.byn:13:5
   |
13 |     label = \"old\"
   |     ^^^^^ used outside the case
   = note: a capture of a part that is not a copy type names that part in place for its case (decision 0032) and is not stored in the variable yet; give the capture a name of its own, and keep a copy to use after the `match`: `kept = label.copy()`"
    );
}

/// A capture name bound in one `match` may be bound again by a later `match`, on another
/// subject or the same one, as Python allows (roadmap 1.9.338, issue #1077): the earlier
/// capture's borrow ended only for a later case of its own `match`. A `match` nested in a case
/// cannot yet capture the name that case captured, since after the inner `match` the outer case
/// would read its own part where Python reads the inner one.
#[test]
fn a_capture_name_can_be_bound_again_by_a_later_match() {
    let program = r#"
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


def two(v: Cat | Dog, w: Cat | Dog) -> str:
    out = ""
    match v:
        case Cat(name=n):
            out += n
        case Dog(name=n):
            out += n
    match w:
        case Cat(name=n):
            out += n
        case Dog():
            out += "dog"
    match v:
        case Cat(name=n):
            out += n
        case Dog():
            out += "dog"
    return out


def nested(v: Cat | Dog, w: Cat | Dog) -> str:
    match v:
        case Cat(name=n):
            match w:
                case Dog(name=n):
                    pass
                case Cat():
                    pass
            return "then " + n
        case Dog():
            return "dog"
"#;
    assert_eq!(
        check_one(program),
        "\
error: `n` is already a capture of the enclosing `case`; capturing it again in a nested `match` is not built yet
  --> main.byn:33:31
   |
33 |                 case Dog(name=n):
   |                               ^ captured again here
   = note: give the inner capture a name of its own"
    );
}

/// A capture whose name already has another type gets that one error, not a second one about
/// the name being used outside the case of the capture that failed (roadmap 1.9.339): a copy
/// field first, and, for `as` names and fields that are not copy types, also (1.9.354). `n`
/// keeps `i64`, so `len(n)` is its own error: a number has no length (1.9.393).
#[test]
fn a_capture_of_another_type_is_reported_once() {
    let program = r#"
class Cat(Struct):
    lives: i64


class Dog(Struct):
    name: str


def count(v: Cat | Dog) -> i64:
    match v:
        case Cat(lives=n):
            return n
        case Dog(name=n):
            return len(n)


def with_as(v: Cat | Dog) -> str:
    match v:
        case Cat() as d:
            return "cat"
        case Dog() as d:
            return "dog"


class Hen(Struct):
    name: str
    eggs: list[i64]


def with_fields(v: Hen | Dog) -> i64:
    match v:
        case Hen(eggs=e):
            return len(e)
        case Dog(name=e):
            return len(e)
"#;
    let errors = check_one(program);
    let reported: Vec<&str> = errors
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    assert_eq!(
        reported,
        [
            "error: `n` has type `i64`, so it cannot hold `str`",
            "error: a value of type `i64` has no length",
            "error: `d` has type `Cat`, so it cannot hold `Dog`",
            "error: `e` has type `list[i64]`, so it cannot hold `str`",
        ]
    );
}

/// A class pattern may name a generic struct through an alias that writes its type arguments,
/// `PI = Pair[i64]` (roadmap 1.9.366, issue #1112): it picks the union member with those
/// arguments, and a subject with other arguments is reported. It was refused as not a struct.
#[test]
fn a_class_pattern_through_an_alias_of_a_generic_struct_checks() {
    let program = r#"
class Pair[T](Struct):
    a: T
    b: T


class Cat(Struct):
    name: str


PI = Pair[i64]
PS = Pair[str]
C = Cat


def union(q: Pair[str] | Pair[i64] | Cat) -> i64:
    match q:
        case PI(a=x):
            return x
        case PS(a=s):
            return 2
        case C(name=n):
            return 3


def wrong(q: Pair[str]) -> str:
    match q:
        case PI(a=x):
            return "i"
        case _:
            return "no"
"#;
    assert_eq!(
        check_one(program),
        "error: a `PI` pattern cannot match a value of type `Pair[str]`
  --> main.byn:27:14
   |
27 |         case PI(a=x):
   |              ^^^^^^^ does not match the subject"
    );
}

/// A capture name read in another `case`, where it was never bound, is reported once, as
/// read before it is assigned; and the advice for a struct capture does not suggest
/// `.copy()`, which is not built for a struct (roadmap 1.9.366).
#[test]
fn a_capture_read_in_another_case_is_reported_once_and_advised_rightly() {
    let program = r"
class Cat(Struct):
    name: str


class Dog(Struct):
    name: str


def take(c: Owned[Cat]) -> None:
    pass


def show(v: Cat | Dog) -> str:
    match v:
        case Cat(name=n):
            return n.copy()
        case Dog():
            return n.copy()


def keep(v: Cat | Dog) -> None:
    match v:
        case Cat() as c:
            take(c)
        case Dog():
            pass
";
    assert_eq!(
        check_one(program),
        "error: `n` is read before it is assigned
  --> main.byn:18:20
   |
18 |             return n.copy()
   |                    ^ read here

error: `c` borrows part of `v`, so it cannot be moved
  --> main.byn:24:18
   |
24 |             take(c)
   |                  ^ moved here
   = note: a capture borrows from its subject (decision 0032); work on a copy: `c.copy()`"
    );
}
