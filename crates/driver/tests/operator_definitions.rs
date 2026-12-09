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

/// Two `__add__` for the same operand type, and a method that is no operator defined twice.
#[test]
fn one_definition_per_operand_type() {
    let program = r#"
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
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r#"error: `V` defines `__add__` twice for a `V` operand
 --> main.byn:7:9
  |
7 |     def __add__(self, other: V) -> V:
  |         ^^^^^^^ defined again
 ::: main.byn:4:9
  |
4 |     def __add__(self, other: V) -> V:
  |         ------- first here
  = note: each definition of an operator method takes a different type of operand, so the compiler can pick one by it (record 0081)

error: `norm` is defined twice in `V`
  --> main.byn:13:9
   |
13 |     def norm(self) -> f64:
   |         ^^^^ defined again
  ::: main.byn:10:9
   |
10 |     def norm(self) -> f64:
   |         ---- first here
   = note: only an operator method such as `__add__` may be defined more than once, once for each type of its other operand (record 0081)"#
    );
}

/// Definitions for `W` and `f64` operands are both kept; an integer literal takes the `f64` one.
#[test]
fn definitions_for_different_operands_check() {
    let program = r#"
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
"#;
    assert_eq!(check(program.strip_prefix('\n').unwrap_or(program)), "");
}

/// Without an in-place method, `ws[pick()] -= w` would compute the index twice, and a method
/// defined twice cannot be called by name yet.
#[test]
fn fallback_on_a_computed_index_and_calls_by_name() {
    let program = r#"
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
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r#"error: `-=` on a struct at a computed index is not built yet without an in-place method
  --> main.byn:17:5
   |
17 |     ws[pick()] -= W(1.0)
   |     ^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: the index would be computed twice; name it first, `i = ...`, or define the in-place method, such as `__iadd__` for `+=`

error: calling `__sub__` by name is not built yet for a class that defines it more than once
  --> main.byn:19:9
   |
19 |     h = ws[0].__sub__(1.0)
   |         ^^^^^^^^^^^^^^^^^^ not built yet
   = note: write the operator instead, which picks the method by its operand's type"#
    );
}
