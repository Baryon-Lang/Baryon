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
    print(phase.value)
";
    assert_eq!(
        check_one(program),
        r"error: a property cannot be assigned
 --> main.byn:8:5
  |
8 |     phase.name = 'SOLID'
  |     ^^^^^^^^^^ computed on every read
  = note: assign another member to the variable; a member's name is written in its class

error: `name` is a property, read without parentheses
 --> main.byn:9:11
  |
9 |     print(phase.name())
  |           ^^^^^^^^^^^^ called as a method
  = note: write `.name`, not `.name()`

error: `Phase` has no attribute `value`
  --> main.byn:10:11
   |
10 |     print(phase.value)
   |           ^^^^^^^^^^^ not defined on this type
   = note: an enum member has `name`, its name in the class; `value` is not built yet (roadmap 1.7.52)"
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
