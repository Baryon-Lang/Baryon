//! `.copy()` of a struct, a list and a `dict` (roadmap 1.9.428), through the type checker: which
//! values have no copy, and what the error says.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001). The build tests in
//! `tests/build/struct_copies.rs` run the copies.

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

/// A file, a random generator, and a struct that has `__del__` and no `copy` have no copy, and
/// neither has a struct, a list or a `dict` that holds one.
#[test]
fn a_value_with_no_copy_is_reported() {
    let program = r#"
from random import Philox


class Handle(Struct):
    number: i64

    def __del__(self: InOut[Self]):
        print("closed", self.number)


class Owner(Struct):
    names: list[str]
    handle: Handle | None


def copies(owner: Owner, files: list[File], generators: dict[str, Philox]):
    a = owner.copy()
    b = files.copy()
    c = generators.copy()
"#;
    assert_eq!(
        check_one(program),
        "error: `Owner` has no copy
  --> main.byn:17:9
   |
17 |     a = owner.copy()
   |         ^^^^^^^^^^^^ copied here
   = note: `Handle` has a `__del__`, which would run once for each copy; give `Handle` a method \
`def copy(self) -> Handle` that says what a copy is

error: `list[File]` has no copy
  --> main.byn:18:9
   |
18 |     b = files.copy()
   |         ^^^^^^^^^^^^ copied here
   = note: a `File` cannot be copied, so neither can a value that holds one; keep it in one \
place, or build the second value yourself

error: `dict[str, Philox]` has no copy
  --> main.byn:19:9
   |
19 |     c = generators.copy()
   |         ^^^^^^^^^^^^^^^^^ copied here
   = note: a `Philox` cannot be copied, so neither can a value that holds one; keep it in one \
place, or build the second value yourself"
    );
}

/// A struct that holds one whose `copy` has another shape than `def copy(self) -> Name` has no
/// copy: its copy would call that method. One whose `copy` has that shape checks clean, `__del__`
/// or not.
#[test]
fn a_held_struct_is_copied_by_its_own_method() {
    let program = r#"
class Odd(Struct):
    items: list[i64]

    def copy(self) -> i64:
        return 1


class Handle(Struct):
    number: i64

    def __del__(self: InOut[Self]):
        print("closed", self.number)

    def copy(self) -> Handle:
        return Handle(self.number + 1)


class Good(Struct):
    handle: Handle


class Bad(Struct):
    odd: Odd


def copies(good: Good, bad: Bad):
    a = good.copy()
    b = bad.copy()
"#;
    assert_eq!(
        check_one(program),
        "error: `Bad` has no copy
  --> main.byn:28:9
   |
28 |     b = bad.copy()
   |         ^^^^^^^^^^ copied here
   = note: a copy of a value with `Odd` in it calls `Odd.copy`, which must borrow `self` and \
return the struct, with no error: `def copy(self) -> Odd`"
    );
}
