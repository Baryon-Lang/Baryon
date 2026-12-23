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

/// `!=` from an `__eq__` that gives something other than a `bool` and a wrong parameter count
/// each get one error.
#[test]
fn a_method_an_operator_cannot_use_is_reported() {
    let program = r"
class V(Struct):
    xs: list[f64]

    def __eq__(self, other: V) -> f64:
        return 1.0

    def __neg__(self, extra: f64) -> V:
        return V([extra])


def main():
    a = V([1.0])
    b = V([2.0])
    print(a != b)
    d = -a
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `!=` needs a `__ne__` here: `__eq__` gives `f64`, which has no opposite
  --> main.byn:14:12
   |
14 |     print(a != b)
   |            ^^^^^ no `__ne__`
   = note: with no `__ne__`, `a != b` is `not (a == b)`, and `not` takes a `bool`

error: `__neg__` takes `self` and nothing else
  --> main.byn:15:9
   |
15 |     d = -a
   |         ^^ wrong parameters"
    );
}

/// Each link of a chain gives a `bool`, and reads its operands: the next link reads one of them
/// again (roadmap 3.34.1).
#[test]
fn a_chain_needs_a_bool_from_methods_that_read() {
    let program = r"
class V(Struct):
    xs: list[f64]

    def __lt__(self, other: V) -> f64:
        return 1.0

    def __gt__(self, other: Owned[V]) -> bool:
        return True


def main():
    a = V([1.0])
    b = V([2.0])
    c = V([3.0])
    print(a < b == None)
    print(a > b > c)
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: a chain of comparisons needs a `bool` from each, but `__lt__` gives `f64`
  --> main.byn:15:12
   |
15 |     print(a < b == None)
   |            ^^^^ not a `bool`
   = note: `a < b < c` is `a < b and b < c`, and `and` takes `bool`s; compare one pair at a time and combine the results

error: `==` cannot compare `V` and `None`
  --> main.byn:15:16
   |
15 |     print(a < b == None)
   |                ^^^^^^^^ no such operation
   = note: `V` defines no `__eq__` that takes `None`

error: a chain of comparisons reads its operands, but `__gt__` takes one over
  --> main.byn:16:12
   |
16 |     print(a > b > c)
   |            ^^^^ `Owned` or `InOut`
   = note: `a < b < c` reads `b` twice; compare one pair at a time and join them with `and`

error: a chain of comparisons reads its operands, but `__gt__` takes one over
  --> main.byn:16:16
   |
16 |     print(a > b > c)
   |                ^^^^ `Owned` or `InOut`
   = note: `a < b < c` reads `b` twice; compare one pair at a time and join them with `and`"
    );
}

/// An `Owned` operand moves and an `InOut` one changes, by the rules of a call's arguments
/// (decision 0081, point 5): each breach of them is reported once.
#[test]
fn an_operator_takes_operands_by_the_rules_of_a_call() {
    let program = r"
class V(Struct):
    xs: list[f64]

    def __add__(self, other: Owned[V]) -> V:
        return other

    def __sub__(self, other: InOut[V]) -> f64:
        return self.xs[0]

    def __iadd__(self: InOut[Self], other: Owned[V]):
        self.xs = other.xs


def second(a: V, b: f64) -> f64:
    return b


def main():
    a = V([1.0])
    b = V([2.0])
    c = a + b
    print(b.xs)
    d = a + a
    e = V([1.0])
    print(second(e, c - e))
    vs = [V([1.0])]
    f = c + vs[0]


def frozen(v: V):
    v += V([1.0])
    print(V([1.0]) - v)
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `b` was moved
  --> main.byn:22:11
   |
22 |     print(b.xs)
   |           ^ read after the move
  ::: main.byn:21:13
   |
21 |     c = a + b
   |             - `b` moved here
   = note: a copy of `V` is not built yet, as `.copy()` on a struct is not; restructure so the value has one owner

error: `a` is moved by this call and also passed to it
  --> main.byn:23:9
   |
23 |     d = a + a
   |         ^ `a` again
  ::: main.byn:23:13
   |
23 |     d = a + a
   |             - `a` is passed as `Owned`
   = note: a value this call moves cannot also be read through another argument; pass a copy: `a.copy()`

error: `e` is changed by a call in this statement and is also used in it
  --> main.byn:25:18
   |
25 |     print(second(e, c - e))
   |                  ^ `e` is used here
  ::: main.byn:25:21
   |
25 |     print(second(e, c - e))
   |                     ----- this call changes `e`
   = note: the rest of the statement may see `e` before or after the call; compute one of them in a statement of its own: `value = c - e`

error: a value cannot be moved out of an element
  --> main.byn:27:13
   |
27 |     f = c + vs[0]
   |             ^^^^^ moved out of an element
   = note: a copy of `V` is not built yet, as `.copy()` on a struct is not; restructure so the value has one owner

error: `v` is a read-only parameter, so it cannot be changed
  --> main.byn:31:5
   |
31 |     v += V([1.0])
   |     ^ changed here
   = note: take it as `InOut[...]` to change the caller's value, or change a copy: `work = v.copy()`

error: `v` is a read-only parameter, so it cannot be changed
  --> main.byn:32:22
   |
32 |     print(V([1.0]) - v)
   |                      ^ changed here
   = note: take it as `InOut[...]` to change the caller's value, or change a copy: `work = v.copy()`"
    );
}

/// A value of a type parameter answers the operators its bound lists and no others (decision 0081,
/// point 7).
#[test]
fn a_type_parameter_has_the_operators_its_trait_lists() {
    let program = r"
class Ring(Protocol):
    def __add__(self, other: Self) -> Self: ...


def f[T: Ring](a: T, b: T) -> T:
    c = a - b
    d = a + 1.0
    e = a < b
    g = -a
    h = abs(a)
    return a + b
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `-` cannot combine `T` and `T`
 --> main.byn:6:9
  |
6 |     c = a - b
  |         ^^^^^ no such operation
  = note: `Ring`, the bound of `T`, lists no `__sub__` that takes `T`, and `Ring`, the bound of `T`, lists no `__rsub__` that takes `T`

error: `+` cannot combine `T` and `f64`
 --> main.byn:7:9
  |
7 |     d = a + 1.0
  |         ^^^^^^^ no such operation
  = note: `Ring`, the bound of `T`, lists no `__add__` that takes `f64`

error: `<` cannot compare `T` and `T`
 --> main.byn:8:10
  |
8 |     e = a < b
  |          ^^^^ no such operation
  = note: `Ring`, the bound of `T`, lists no `__lt__` that takes `T`, and `Ring`, the bound of `T`, lists no `__gt__` that takes `T`

error: `-` does not apply to `T`
 --> main.byn:9:9
  |
9 |     g = -a
  |         ^^ no such operation
  = note: `Ring`, the bound of `T`, lists no `__neg__`

error: a value of type `T` has no absolute value
  --> main.byn:10:13
   |
10 |     h = abs(a)
   |             ^ no `__abs__`
   = note: `Ring`, the bound of `T`, lists no `__abs__`"
    );
}

/// `__iadd__` that only reads `self` cannot change the target.
#[test]
fn an_in_place_method_takes_its_target_as_in_out() {
    let program = r"
class V(Struct):
    xs: list[f64]

    def __iadd__(self, other: V):
        print(other.xs)


def main():
    a = V([1.0])
    a += V([2.0])
";
    assert_eq!(
        check(program.strip_prefix('\n').unwrap_or(program)),
        r"error: `__iadd__` cannot change its target, which it only reads
  --> main.byn:10:5
   |
10 |     a += V([2.0])
   |     ^^^^^^^^^^^^^ changes nothing
   = note: an in-place operator method takes `self: InOut[Self]` and changes it"
    );
}
