//! Operators on user types (roadmap 3.34, decision 0081): what the checker says where an
//! operator is written and no method answers it, or the method is in a form not built yet. The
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

/// Neither operand's class has a method for the operator: the note names the forward form and the
/// reflected form that were looked for, once each side that is a struct.
#[test]
fn a_missing_method_names_both_forms() {
    let program = r"
class V(Struct):
    xs: list[f64]


def main():
    a = V([1.0])
    b = V([2.0])
    c = a - b
    d = a + 1.0
    e = 1.0 + a
    a @= b
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `-` cannot combine `V` and `V`
 --> main.byn:8:9
  |
8 |     c = a - b
  |         ^^^^^ no such operation
  = note: `V` defines no `__sub__` that takes `V`, and `V` defines no `__rsub__` that takes `V`

error: `+` cannot combine `V` and `f64`
 --> main.byn:9:9
  |
9 |     d = a + 1.0
  |         ^^^^^^^ no such operation
  = note: `V` defines no `__add__` that takes `f64`

error: `+` cannot combine `f64` and `V`
  --> main.byn:10:9
   |
10 |     e = 1.0 + a
   |         ^^^^^^^ no such operation
   = note: `V` defines no `__radd__` that takes `f64`

error: `@` cannot combine `V` and `V`
  --> main.byn:11:5
   |
11 |     a @= b
   |     ^^^^^^ no such operation
   = note: `V` defines no `__matmul__` that takes `V`, and `V` defines no `__rmatmul__` that takes `V`"
    );
}

/// Comparisons and unary operators name the one method each looks for; `not` has no method.
#[test]
fn a_missing_comparison_or_unary_method_is_named() {
    let program = r"
class V(Struct):
    xs: list[f64]


def main():
    a = V([1.0])
    b = V([2.0])
    print(a == b)
    print(a > 1.0)
    print(not a)
    k = ~a
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `==` cannot compare `V` and `V`
 --> main.byn:8:12
  |
8 |     print(a == b)
  |            ^^^^^ no such operation
  = note: `V` defines no `__eq__` that takes `V`

error: `>` cannot compare `V` and `f64`
 --> main.byn:9:12
  |
9 |     print(a > 1.0)
  |            ^^^^^^ no such operation
  = note: `V` defines no `__gt__` that takes `f64`

error: `not` does not apply to `V`
  --> main.byn:10:11
   |
10 |     print(not a)
   |           ^^^^^ no such operation

error: `~` does not apply to `V`
  --> main.byn:11:9
   |
11 |     k = ~a
   |         ^^ no such operation
   = note: `V` defines no `__invert__`"
    );
}

/// A method for one operand type does not answer another: `V + V` is defined, `V + str` is not.
#[test]
fn an_operator_picks_by_operand_type() {
    let program = r#"
class V(Struct):
    xs: list[f64]

    def __add__(self, other: V) -> V:
        return V([self.xs[0] + other.xs[0]])


def main():
    a = V([1.0])
    b = a + a
    c = a + "one"
"#;
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r#"error: `+` cannot combine `V` and `str`
  --> main.byn:11:9
   |
11 |     c = a + "one"
   |         ^^^^^^^^^ no such operation
   = note: `V` defines no `__add__` that takes `str`"#
    );
}

/// `__isub__` written as Python writes it, with `return self`, is an error at the method and where
/// `-=` uses it.
#[test]
fn an_in_place_method_returns_nothing() {
    let program = r"
class V(Struct):
    xs: list[f64]

    def __isub__(self: InOut[Self], other: V) -> V:
        return self


def main():
    a = V([1.0])
    b = V([2.0])
    a -= b
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `self` is borrowed from the caller as `InOut`, so it cannot be moved
 --> main.byn:5:16
  |
5 |         return self
  |                ^^^^ moved here
  = note: a copy of `V` is not built yet, as `.copy()` on a struct is not; restructure so the value has one owner, or assign it a new value in place

error: an in-place operator method returns nothing: `__isub__`
  --> main.byn:11:5
   |
11 |     a -= b
   |     ^^^^^^ returns a value
   = note: it changes `self` where it is, through `self: InOut[Self]`, so Python's `return self` is left out"
    );
}

/// `+=` changes its target, so a read-only parameter cannot be one, and the target cannot also be
/// the other operand.
#[test]
fn in_place_changes_need_a_changeable_target() {
    let program = r"
class V(Struct):
    xs: list[f64]

    def __iadd__(self: InOut[Self], other: V):
        self.xs[0] += other.xs[0]


def frozen(v: V, w: V):
    v += w


def main():
    a = V([1.0])
    a += a
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `v` is a read-only parameter, so it cannot be changed
 --> main.byn:9:5
  |
9 |     v += w
  |     ^ changed here
  = note: take it as `InOut[...]` to change the caller's value, or change a copy: `work = v.copy()`

error: `a` is changed by this call and also passed to it
  --> main.byn:14:10
   |
14 |     a += a
   |          ^ `a` again
  ::: main.byn:14:5
   |
14 |     a += a
   |     - `a` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `a.copy()`"
    );
}

/// A chain with a struct in it, `!=` from an `__eq__` that gives something other than a `bool`,
/// an `Owned` operand and a wrong parameter count each get one error.
#[test]
fn forms_not_built_yet_say_so() {
    let program = r"
class V(Struct):
    xs: list[f64]

    def __lt__(self, other: V) -> bool:
        return self.xs[0] < other.xs[0]

    def __eq__(self, other: V) -> f64:
        return 1.0

    def __mul__(self, other: Owned[V]) -> V:
        return other

    def __neg__(self, extra: f64) -> V:
        return V([extra])


def main():
    a = V([1.0])
    b = V([2.0])
    print(a < b < a)
    print(a != b)
    c = a * V([3.0])
    d = -a
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: a chain of comparisons with a struct in it is not built yet
  --> main.byn:20:11
   |
20 |     print(a < b < a)
   |           ^^^^^^^^^ not built yet
   = note: compare one pair at a time and join them with `and`

error: `!=` needs a `__ne__` here: `__eq__` gives `f64`, which has no opposite
  --> main.byn:21:12
   |
21 |     print(a != b)
   |            ^^^^^ no `__ne__`
   = note: with no `__ne__`, `a != b` is `not (a == b)`, and `not` takes a `bool`

error: this form of `__mul__` is not built yet
  --> main.byn:22:9
   |
22 |     c = a * V([3.0])
   |         ^^^^^^^^^^^^ not built yet
   = note: an operator method reads `self` and its other operand, the default for a parameter; it has no type parameters of its own

error: `__neg__` takes `self` and nothing else
  --> main.byn:23:9
   |
23 |     d = -a
   |         ^^ wrong parameters"
    );
}
