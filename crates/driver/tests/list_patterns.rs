//! What the checker says about patterns on lists in `match` (roadmap 1.7.121.8): a length no case
//! handles, an item of another type, a `*rest` that would copy elements that own memory, and the
//! list changed while a case borrows an item. The programs that run are in
//! `build/list_patterns.rs`.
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

/// Each `match` misses a length or a value at one.
#[test]
fn every_length_needs_a_case() {
    let program = r"def f(xs: list[bool], held: list[int] | None):
    match xs:
        case [x]:
            print(x)
        case [x, *_]:
            print(x)
    match xs:
        case [] | [_]:
            print(1)
    match xs:
        case []:
            print(0)
        case [True, *_]:
            print(1)
    match held:
        case None:
            print(0)
        case [_, *rest]:
            print(rest)
";
    let expected = r"
error: this `match` does not handle `[]`
 --> main.byn:2:11
  |
2 |     match xs:
  |           ^^ not every value is handled
  = note: add `case []:`, or `case _:` for every value not matched yet; a `case` with an `if` guard may not match, so it does not count

error: this `match` does not handle `[_, _, *_]`
 --> main.byn:7:11
  |
7 |     match xs:
  |           ^^ not every value is handled
  = note: add `case [_, _, *_]:`, or `case _:` for every value not matched yet; a `case` with an `if` guard may not match, so it does not count

error: this `match` does not handle `[False, *_]`
  --> main.byn:10:11
   |
10 |     match xs:
   |           ^^ not every value is handled
   = note: add `case [False, *_]:`, or `case _:` for every value not matched yet; a `case` with an `if` guard may not match, so it does not count

error: this `match` does not handle `[]`
  --> main.byn:15:11
   |
15 |     match held:
   |           ^^^^ not every value is handled
   = note: add `case []:`, or `case _:` for every value not matched yet; a `case` with an `if` guard may not match, so it does not count";
    assert_eq!(check_one(program), expected.trim_start());
}

/// A pattern of another type, a tuple's `*rest`, copies nobody asked for, and the list changed
/// under a capture.
#[test]
fn what_a_list_pattern_cannot_do() {
    let program = r#"def f(xs: list[int], rows: list[list[int]], words: list[str], pair: tuple[int, int]):
    match xs:
        case ["a", x]:
            print(x)
        case _:
            print(0)
    match rows:
        case [first, *rest]:
            print(first, rest)
        case _:
            print(0)
    match pair:
        case (a, *b):
            print(a, b)


def g(words: InOut[list[str]]):
    match words:
        case [first, *rest]:
            rest.append("b")
            words.append("a")
            print(first, rest)
        case _:
            print(0)
"#;
    let expected = r#"
error: a pattern of type `str` cannot match a value of type `i64`
 --> main.byn:3:15
  |
3 |         case ["a", x]:
  |               ^^^ does not match the subject

error: a `*` capture of a `list[list[i64]]` would copy elements that own memory
 --> main.byn:8:22
  |
8 |         case [first, *rest]:
  |                      ^^^^^ not copied unasked
  = note: write `*_`, which copies nothing, and read the elements from the list

error: this kind of pattern is not supported
  --> main.byn:13:18
   |
13 |         case (a, *b):
   |                  ^^ not supported
   = note: a `case` matches literals, enum members, `True`, `False`, `None`, tuples, classes, names and `_`

error: `words` cannot be changed while `first` borrows part of `words`
  --> main.byn:21:13
   |
21 |             words.append("a")
   |             ^^^^^ changed here
  ::: main.byn:18:11
   |
18 |     match words:
   |           ----- `first` borrows from this subject until its `case` ends
   = note: do this after the `match`; keep a copy to use after it: `kept = first.copy()`"#;
    assert_eq!(check_one(program), expected.trim_start());
}

/// The first items one case names and the last ones another does are apart in a long list, so
/// these cases miss `[True, False, False]`.
#[test]
fn both_ends_of_a_list_are_told_apart() {
    let program = r#"
def f(flags: list[bool]):
    match flags:
        case []:
            print("none")
        case [_]:
            print("one")
        case [*_, True, _]:
            print("last but one")
        case [False, *_, _]:
            print("first")
"#;
    let expected = r"
error: this `match` does not handle `[True, *_, False, True]`
 --> main.byn:3:11
  |
3 |     match flags:
  |           ^^^^^ not every value is handled
  = note: add `case [True, *_, False, True]:`, or `case _:` for every value not matched yet; a `case` with an `if` guard may not match, so it does not count";
    assert_eq!(check_one(program), expected.trim_start());
}

/// A `*rest` named as the matched variable would free the list the pattern and the later cases
/// still read; a subject that is a value of its own, such as `xs.copy()`, is not in the way.
#[test]
fn a_rest_cannot_replace_the_matched_list() {
    let program = r#"
def main():
    xs = [1, 2, 3]
    match xs:
        case [*xs, last]:
            print(xs, last)
        case []:
            pass
    match xs:
        case [*xs, last] if last > 100:
            print("big")
        case [a, b, c]:
            print("three")
        case _:
            print("other")
    ys = [4, 5]
    match xs if len(ys) > 2 else ys:
        case [*xs, last]:
            print(xs, last)
        case []:
            pass
    match xs.copy():
        case [*xs, _]:
            print(xs)
        case []:
            pass
"#;
    let expected = r"
error: `*xs` would replace the list being matched
 --> main.byn:5:16
  |
5 |         case [*xs, last]:
  |                ^^ the name of the matched variable
 ::: main.byn:4:11
  |
4 |     match xs:
  |           -- matched here
  = note: give it another name, such as `*rest`, or match a copy: `match xs.copy():`

error: `*xs` would replace the list being matched
  --> main.byn:10:16
   |
10 |         case [*xs, last] if last > 100:
   |                ^^ the name of the matched variable
  ::: main.byn:9:11
   |
 9 |     match xs:
   |           -- matched here
   = note: give it another name, such as `*rest`, or match a copy: `match xs.copy():`

error: `*xs` would replace the list being matched
  --> main.byn:18:16
   |
18 |         case [*xs, last]:
   |                ^^ the name of the matched variable
  ::: main.byn:17:11
   |
17 |     match xs if len(ys) > 2 else ys:
   |           ------------------------- matched here
   = note: give it another name, such as `*rest`, or match a copy: `match xs.copy():`";
    assert_eq!(check_one(program), expected.trim_start());
}
