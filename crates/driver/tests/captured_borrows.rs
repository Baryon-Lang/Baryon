//! Captures that borrow their part of a `match` subject in place (decision 0032), where the
//! subject is itself a borrow other than a read-only parameter: a loop variable that borrows
//! its element, or another capture (roadmap 1.9.357, issue #1097, found by the pre-tag
//! re-scan as S31). Lowering named such a capture in place but the checker did not know it
//! borrowed, so moving it freed the caller's memory twice. The checker now decides, and
//! lowering reads its decision. A capture bound to a variable of a wider type is refused when
//! read after its `match` too (1.9.358, S30). A capture that stores its value, such as a
//! copy type, can take a name another `match` binds as a borrowing capture (1.9.388, R32).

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

/// A capture of a loop variable's part and a capture of a capture's part borrow, so moving
/// either is refused.
#[test]
fn a_capture_of_a_loop_variable_or_a_capture_cannot_be_moved() {
    let program = r"
class Cat(Struct):
    name: str


class Box(Struct):
    pet: Cat


def keep(text: Owned[str]) -> i64:
    return len(text)


def names(cats: list[Cat]) -> list[str]:
    found: list[str] = []
    for cat in cats:
        match cat:
            case Cat(name=n):
                found.append(n)
    return found


def tell(box: Box) -> i64:
    match box:
        case Box(pet=pet):
            match pet:
                case Cat(name=n):
                    return keep(n)
";
    assert_eq!(
        check_one(program),
        "\
error: `n` borrows part of `cat`, so it cannot be moved
  --> main.byn:18:30
   |
18 |                 found.append(n)
   |                              ^ moved here
   = note: a capture borrows from its subject (decision 0032); work on a copy: `n.copy()`

error: `n` borrows part of `pet`, so it cannot be moved
  --> main.byn:27:33
   |
27 |                     return keep(n)
   |                                 ^ moved here
   = note: a capture borrows from its subject (decision 0032); work on a copy: `n.copy()`"
    );
}

/// A borrowing capture bound to a variable of a wider type is not stored in it, so the
/// variable is refused outside the capture's case, as it is for a variable of the capture's
/// own type; before, the read after the `match` read `None` as a `Cat`.
#[test]
fn a_capture_into_a_wider_variable_is_used_only_in_its_case() {
    let program = r"
class Cat(Struct):
    name: str


def latest(seen: Cat) -> None:
    last: Cat | None = None
    match seen:
        case last:
            print(last.name)
    print(last)
";
    let errors = check_one(program);
    let reported: Vec<&str> = errors
        .lines()
        .filter(|line| line.starts_with("error:"))
        .collect();
    assert_eq!(
        reported,
        [
            "error: `last` is a capture that borrows part of its `match` subject; using it \
             outside its `case` is not built yet"
        ]
    );
}

/// A capture of a copy type stores its value, so it may take the name an earlier `match` bound
/// as a borrowing capture of a wider type, and is read in its own case; before, it was refused
/// as that borrowing capture used outside its case.
#[test]
fn a_copy_capture_may_reuse_a_borrowing_capture_name() {
    let program = r#"
class Cat(Struct):
    name: str


class V(Struct, Copy):
    x: i64


class Holder(Struct):
    first: Cat
    v: V


def show(item: V | Cat) -> str:
    match item:
        case V(x=x):
            return f"v {x}"
        case Cat(name=n):
            return "cat " + n


def both(h: Holder, m: V | Cat) -> None:
    match m:
        case mixed:
            print(show(mixed))
    match h:
        case Holder(v=mixed):
            print(show(mixed))
"#;
    assert_eq!(check_one(program), "");
}

/// A capture of a variable a `prange` body shares and only reads borrows it, since the body
/// receives the variable as a read-only parameter, so moving the capture is refused (roadmap
/// 1.9.1153, Neon's issue #1572). Before, the move passed the check and the build stopped
/// with a compiler bug. The capture of a
/// variable the body assigns borrows it too (roadmap 1.7.63).
#[test]
fn a_capture_of_a_variable_a_prange_body_shares_cannot_be_moved() {
    let program = r"
class Wrap(Struct):
    arr: Array[f64, 1]


class Other(Struct):
    arr: Array[f64, 1]


def eat(w: Owned[Wrap]) -> f64:
    return w.arr[0]


def main():
    u: Wrap | Other = Wrap(arr=Array([6.0, 7.0]))
    out = Array.zeros((4,))
    for i in prange(4):
        match u:
            case Wrap() as ww:
                out[i] = eat(ww)
            case Other() as oo:
                out[i] = oo.arr[1]
    for i in prange(4):
        v: Wrap | Other = Wrap(arr=Array([1.0, 2.0]))
        match v:
            case Wrap() as vv:
                out[i] = eat(vv)
            case Other() as oo:
                out[i] = oo.arr[1]
    print(out.sum())
";
    assert_eq!(
        check_one(program),
        "\
error: `ww` borrows part of `u`, so it cannot be moved
  --> main.byn:19:30
   |
19 |                 out[i] = eat(ww)
   |                              ^^ moved here
   = note: a capture borrows from its subject (decision 0032); read the parts you need \
inside the case, as `ww.copy()` is not built yet for a struct

error: `vv` borrows part of `v`, so it cannot be moved
  --> main.byn:26:30
   |
26 |                 out[i] = eat(vv)
   |                              ^^ moved here
   = note: a capture borrows from its subject (decision 0032); read the parts you need \
inside the case, as `vv.copy()` is not built yet for a struct"
    );
}

/// A case whose capture borrows from a local variable cannot change or move that variable, as a
/// loop cannot change the list it goes over (roadmap 1.7.63).
#[test]
fn a_subject_cannot_change_while_a_capture_borrows_from_it() {
    let program = r"
def eat(text: Owned[str]) -> None:
    pass


def main():
    line = 'go'.upper()
    match line:
        case other:
            line = 'stop'
            print(other)
    words = [line.copy()]
    match words[0]:
        case word:
            words.append(word.copy())
    match line:
        case other:
            eat(line)
    print(words)
";
    assert_eq!(
        check_one(program),
        "\
error: `line` cannot be changed while `other` borrows part of `line`
 --> main.byn:9:13
  |
9 |             line = 'stop'
  |             ^^^^ changed here
 ::: main.byn:7:11
  |
7 |     match line:
  |           ---- `other` borrows from this subject until its `case` ends
  = note: do this after the `match`; keep a copy to use after it: `kept = other.copy()`

error: `words` cannot be changed while `word` borrows part of `words[0]`
  --> main.byn:14:13
   |
14 |             words.append(word.copy())
   |             ^^^^^ changed here
  ::: main.byn:12:11
   |
12 |     match words[0]:
   |           -------- `word` borrows from this subject until its `case` ends
   = note: do this after the `match`; keep a copy to use after it: `kept = word.copy()`

error: `line` cannot be moved while `other` borrows part of `line`
  --> main.byn:17:17
   |
17 |             eat(line)
   |                 ^^^^ moved here
  ::: main.byn:15:11
   |
15 |     match line:
   |           ---- `other` borrows from this subject until its `case` ends
   = note: do this after the `match`; keep a copy to use after it: `kept = other.copy()`"
    );
}
