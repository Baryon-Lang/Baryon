//! Operator methods defined more than once (roadmap 3.34, decision 0081, point 6): one
//! definition for each type of the other operand, picked by decision 0067's rules. The
//! rendered diagnostics are compared in full.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `text` as a one-file package and returns every diagnostic, rendered and joined by blank
/// lines. An empty string means the package is clean.
fn check(text: &str) -> String {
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

/// Two `__add__` for the same operand type, and a method that is no operator defined twice
/// with the same parameters: each pair could never be told apart (decision 0086).
#[test]
fn one_definition_per_operand_type() {
    let program = r"
class V(Struct):
    xs: list[f64]

    def __add__(self, other: V) -> V:
        return V([self.xs[0] + other.xs[0]])

    def __add__(self, other: V) -> V:
        return V([0.0])

    def norm(self) -> f64:
        return self.xs[0]

    def norm(self) -> f64:
        return 2.0


def main():
    pass
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `V` defines `__add__` twice with the same parameter types
 --> main.byn:7:9
  |
7 |     def __add__(self, other: V) -> V:
  |         ^^^^^^^ defined again
 ::: main.byn:4:9
  |
4 |     def __add__(self, other: V) -> V:
  |         ------- first here
  = note: each definition of a method takes different parameter types, so the compiler can pick one by its arguments (decision 0086)

error: `V` defines `norm` twice with the same parameter types
  --> main.byn:13:9
   |
13 |     def norm(self) -> f64:
   |         ^^^^ defined again
  ::: main.byn:10:9
   |
10 |     def norm(self) -> f64:
   |         ---- first here
   = note: each definition of a method takes different parameter types, so the compiler can pick one by its arguments (decision 0086)"
    );
}

/// Definitions for `W` and `f64` operands are both kept; an integer literal takes the `f64` one.
#[test]
fn definitions_for_different_operands_check() {
    let program = r"
class W(Struct, Copy):
    x: f64

    def __sub__(self, other: W) -> W:
        return W(self.x - other.x)

    def __sub__(self, other: f64) -> W:
        return W(self.x - other)


def main():
    a = W(3.0) - W(1.0)
    b = a - 1.0
    c = b - 1
    c -= 0.5
    print(c.x)
";
    assert_eq!(check(program.strip_prefix('\n').unwrap_or(program)), "");
}

/// Without an in-place method, `ws[pick()] -= w` is a subtraction and an assignment. A method
/// defined twice may be called by name, picked by its argument (decision 0086).
#[test]
fn fallback_on_a_computed_index_and_calls_by_name() {
    let program = r"
class W(Struct, Copy):
    x: f64

    def __sub__(self, other: W) -> W:
        return W(self.x - other.x)

    def __sub__(self, other: f64) -> W:
        return W(self.x - other)


def pick() -> int:
    return 0


def main():
    ws = [W(1.0), W(2.0)]
    ws[pick()] -= W(1.0)
    ws[0] -= 1.0
    h = ws[0].__sub__(1.0)
";
    assert_eq!(check(program.strip_prefix('\n').unwrap_or(program)), "");
}

/// An operand two definitions hold equally well, `A` in both `A | B` and `A | C`, is an
/// ambiguous operator, reported once with both definitions (roadmap 1.9.451); `B` fits only
/// one and is clean.
#[test]
fn an_operand_two_definitions_hold_equally_is_ambiguous() {
    let program = r#"
class A(Struct):
    name: str


class B(Struct):
    name: str


class C(Struct):
    name: str


class S(Struct):
    x: f64

    def __add__(self, k: A | B) -> str:
        return "A or B"

    def __add__(self, k: A | C) -> str:
        return "A or C"


def main():
    print(S(1.0) + A("a"), S(1.0) + B("b"))
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r#"error: this operand fits more than one `__add__` of `S`
  --> main.byn:24:20
   |
24 |     print(S(1.0) + A("a"), S(1.0) + B("b"))
   |                    ^^^^^^ ambiguous operator
   = note: the overloads are `def __add__(self, k: A | B) -> str`, `def __add__(self, k: A | C) -> str`"#
    );
}

/// An operand with an error of its own gets no second one from an operator with several
/// definitions: which was meant is not known (roadmap 4.2.18.30).
#[test]
fn an_operand_with_an_error_is_not_ambiguous_too() {
    let program = r"
class Length(Struct):
    x: f64

    def __eq__(self, other: Length) -> bool:
        return self.x == other.x

    def __eq__(self, other: f64) -> bool:
        return self.x == other


def main():
    print(Length(1.0) == missing)
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: undefined name `missing`
  --> main.byn:12:26
   |
12 |     print(Length(1.0) == missing)
   |                          ^^^^^^^ not defined in this scope"
    );
}

/// A quantity on the left of a class whose definitions differ in the unit they keep: a unit with
/// no definition is refused with what to write, `a + 3.0 * u.arcmin`, and one with a definition is
/// clean (roadmap 4.2.18.24).
#[test]
fn a_quantity_on_the_left_in_a_unit_the_class_does_not_hold_says_what_to_write() {
    let program = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import Angle


def main() -> Raises[None, ValueError]:
    a = Angle(1.0, "deg")
    print(3.0 * u.deg + a, a + 3.0 * u.arcmin)
    print(3.0 * u.arcmin - a)
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: this operand fits more than one `__rsub__` of `Angle[f64]`
 --> main.byn:8:11
  |
8 |     print(3.0 * u.arcmin - a)
  |           ^^^^^^^^^^^^^^ ambiguous operator
  = note: the result keeps the unit on the left, and `Angle[f64]` has no form in this one: write the `Angle[f64]` first, `a + q` for `q + a`, or convert the quantity with `.to(...)`"
    );
}
