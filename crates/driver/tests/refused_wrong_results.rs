//! Programs Neon found that gave a wrong result or reached lowering unchecked, now refused by
//! the checker with the full rendered error (Neon's issues #1272, #1330, #1341, #1353 and
//! #1354). Each test is the issue's own reproducer, cut down, and fails without its fix.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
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

/// A field that may be `None`, called without a check, is reported as one (roadmap 1.9.927,
/// Neon's issue #1272), and a list called is a value that cannot be called: both reached
/// lowering, which failed on them as on values of no known kind.
#[test]
fn calling_a_value_that_may_be_none_or_is_no_function_is_refused() {
    let program = r"class Scale(Struct):
    k: f64

    def __call__(self, x: f64) -> f64:
        return self.k * x


class Holder(Struct):
    f: Scale | None


def main() -> None:
    h = Holder(None)
    print(h.f(0.5))
    xs = [1, 2]
    print(xs(3))
";
    assert_eq!(
        check_one(program),
        "\
error: this value may be `None`
  --> main.byn:14:11
   |
14 |     print(h.f(0.5))
   |           ^^^ has type `Scale | None`
   = note: give it a name and check it first: `if value is not None:`

error: `xs` has type `list[i64]`, which cannot be called
  --> main.byn:16:11
   |
16 |     print(xs(3))
   |           ^^^^^ not a function"
    );
}

/// A chain that starts with `is not None` and goes on to a struct's `==` is a chain of
/// comparisons with a struct in it, not built yet (roadmap 1.9.877, Neon's issue #1330): it
/// was refused as computing `None` twice once `None` was shared, and before that it gave
/// `False` without calling `__eq__`.
#[test]
fn a_chain_from_is_none_to_a_struct_comparison_is_refused() {
    let program = r"class S(Struct):
    x: i64

    def __eq__(self, other: S | None) -> bool:
        return other is not None and self.x == other.x


def main() -> None:
    a = S(1)
    b = S(2)
    print(a is not None == b)
";
    assert_eq!(
        check_one(program),
        "\
error: a chain of comparisons with a struct in it is not built yet
  --> main.byn:11:11
   |
11 |     print(a is not None == b)
   |           ^^^^^^^^^^^^^^^^^^ not built yet
   = note: compare one pair at a time and join them with `and`"
    );
}

/// A negative index cannot count from the end of a tuple with an unpacked part, whose length
/// each call fixes (roadmap 1.9.884, Neon's issue #1341): counted on the items as written,
/// `t[-1]` of `tuple[f64, *Ts]` read the `f64`.
#[test]
fn a_negative_index_into_a_variadic_tuple_is_refused() {
    let program = r#"def last_item[*Ts](t: tuple[f64, *Ts]) -> str:
    return f"{t[-1]}"


def main() -> None:
    print(last_item((42.5, 99, "hello")))
"#;
    assert_eq!(
        check_one(program),
        "\
error: a negative index cannot count from the end of a tuple with an unpacked part
 --> main.byn:2:17
  |
2 |     return f\"{t[-1]}\"
  |                 ^^ `*Ts` has a length known only at each call
  = note: count from the start, or take the items as a parameter of their own"
    );
}

/// A property is read, never called: through its class, `Plain.size(p)` (roadmap 1.9.895,
/// Neon's issue #1353), and on a union, `u.f()` (roadmap 1.9.896, Neon's issue #1354), each
/// ran it as a method.
#[test]
fn calling_a_property_through_its_class_or_a_union_is_refused() {
    let program = r"class A(Struct):
    v: i64

    @property
    def f(self) -> i64:
        return self.v


class B(Struct):
    v: i64

    @property
    def f(self) -> i64:
        return self.v + 1


def main() -> None:
    a = A(4)
    print(A.f(a))
    u: A | B = B(10)
    print(u.f())
";
    assert_eq!(
        check_one(program),
        "\
error: `f` is a property, which cannot be called through its class
  --> main.byn:19:13
   |
19 |     print(A.f(a))
   |             ^ a property
   = note: read it from a value: `value.f`

error: `f` is a property, read without parentheses
  --> main.byn:21:11
   |
21 |     print(u.f())
   |           ^^^^^ called as a method
   = note: write `.f`, not `.f()`"
    );
}
