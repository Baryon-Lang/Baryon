//! Enum members' attributes and the `enum` module (roadmap 1.7.52), end to end: programs go
//! through every stage up to the type checker, and the rendered diagnostics are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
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

/// A member's name cannot be assigned or called, and a member has no other attribute.
#[test]
fn misused_member_names_are_explained() {
    let program = r"
from enum import Enum

class Phase(Enum):
    GAS = 1

def f():
    phase = Phase.GAS
    phase.name = 'SOLID'
    print(phase.name())
    print(phase.size)
";
    assert_eq!(
        check_one(program),
        r"error: a property cannot be assigned
 --> main.byn:8:5
  |
8 |     phase.name = 'SOLID'
  |     ^^^^^^^^^^ computed on every read
  = note: assign another member to the variable; a member's name and value are written in its class

error: `name` is a property, read without parentheses
 --> main.byn:9:11
  |
9 |     print(phase.name())
  |           ^^^^^^^^^^^^ called as a method
  = note: write `.name`, not `.name()`

error: `Phase` has no attribute `size`
  --> main.byn:10:11
   |
10 |     print(phase.size)
   |           ^^^^^^^^^^ not defined on this type
   = note: an enum member has `name`, its name in the class, and `value`, what is written after it"
    );
}

/// The base must be written `Enum`, since the word alone says what the class is.
#[test]
fn another_name_for_enum_is_refused_as_a_base() {
    let program = r"
import enum
from enum import Enum as Base

class Phase(enum.Enum):
    pass

class Color(Base):
    pass
";
    assert_eq!(
        check_one(program),
        r"error: a class cannot inherit from `enum.Enum`
 --> main.byn:4:13
  |
4 | class Phase(enum.Enum):
  |             ^^^^^^^^^ another name for `Enum`
  = note: write `from enum import Enum`, then `Enum` as the base

error: a class cannot inherit from `Base`
 --> main.byn:7:13
  |
7 | class Color(Base):
  |             ^^^^ another name for `Enum`
  = note: write `from enum import Enum`, then `Enum` as the base"
    );
}

/// A `value` or a lookup needs one type for the class's values, whatever else the class is used
/// for, and `auto()` a whole number to count on from.
#[test]
fn values_without_one_type_are_explained() {
    let program = r#"
from enum import Enum, auto


class Mixed(Enum):
    A = 1
    B = "b"


class Unread(Enum):
    A = (1, 2)


class Counted(Enum):
    A = 1.5
    B = auto()


class Empty(Enum):
    pass


class Bits(Enum):
    ON = True
    OFF = ON & False


def main():
    print(Bits.OFF.value)
    print(Mixed.A.name, Mixed.A.value)
    print(Mixed(1))
    print(Unread.A.value)
    print(Empty(1))
    print(auto())
"#;
    assert_eq!(
        check_one(program),
        r"error: `auto()` cannot count on from `A`, whose value is not a whole number
  --> main.byn:15:9
   |
15 |     B = auto()
   |         ^^^^^^ no next value
   = note: write the value out

error: cannot read a `value` of `Bits`: Baryon does not read the value of `OFF`
  --> main.byn:28:11
   |
28 |     print(Bits.OFF.value)
   |           ^^^^^^^^^^^^^^ has no type
   = note: a member's value is a number, a `bool`, `auto()` or a `str` in one piece and without a backslash

error: cannot read a `value` of `Mixed`, whose values are not of one type
  --> main.byn:29:25
   |
29 |     print(Mixed.A.name, Mixed.A.value)
   |                         ^^^^^^^^^^^^^ has no one type
   = note: `A` is of type `i64` and `B` of type `str`; give every member a value of one type

error: cannot look a member up in `Mixed`, whose values are not of one type
  --> main.byn:30:11
   |
30 |     print(Mixed(1))
   |           ^^^^^^^^ has no one type
   = note: `A` is of type `i64` and `B` of type `str`; give every member a value of one type

error: cannot read a `value` of `Unread`: Baryon does not read the value of `A`
  --> main.byn:31:11
   |
31 |     print(Unread.A.value)
   |           ^^^^^^^^^^^^^^ has no type
   = note: a member's value is a number, a `bool`, `auto()` or a `str` in one piece and without a backslash

error: cannot look a member up in `Empty`, which has no members
  --> main.byn:32:11
   |
32 |     print(Empty(1))
   |           ^^^^^^^^ has no type

error: `auto()` is the value of an enum member
  --> main.byn:33:11
   |
33 |     print(auto())
   |           ^^^^^^ not a member's value
   = note: write it in the class, such as `GAS = auto()`"
    );
}

/// A lookup is a call that can fail: its argument has the type of the values, and its `ValueError`
/// is handled or passed on.
#[test]
fn a_lookup_is_checked_as_a_call() {
    let program = r#"
class Phase(Enum):
    GAS = 1


def main():
    print(Phase("a"))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `value` has type `i64`, found `str`
 --> main.byn:6:17
  |
6 |     print(Phase("a"))
  |                 ^^^ type `str`

error: `Phase` can fail with `ValueError`, which is not handled here
 --> main.byn:6:11
  |
6 |     print(Phase("a"))
  |           ^^^^^^^^^^ can fail with `ValueError`
  = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, ValueError]`"#
    );
}
