//! Default type arguments, `@default_types(f64)` on a generic class (card 182, decision 0091,
//! roadmap 1.7.35): a bare class name in an annotation, a function called through the class
//! and a constructor whose arguments leave a type parameter open take the default, while a
//! constructor whose arguments fix it keeps what they say.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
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

/// A bare `Slot` means `Slot[f64]` in a parameter, a return type and a field; `Slot.zero()`
/// and `Slot.empty()`, whose arguments say nothing of `V`, make a `Slot[f64]`; and
/// `Slot(xs)` with an array still makes a `Slot[Array[f64, 1]]`, which a `Slot[f64]`
/// parameter refuses.
#[test]
fn a_bare_class_takes_its_default_where_nothing_else_says() {
    let program = r"
@default_types(f64)
class Slot[V](Struct, Copy):
    value: V

    def zero() -> Slot[f64]:
        return Slot(0.0)

    def empty(self: Slot[f64]) -> bool:
        return self.value == 0.0


class Holder(Struct):
    slot: Slot


def doubled(s: Slot) -> Slot:
    return Slot(s.value * 2.0)


def main():
    one = Slot.zero()
    print(doubled(one).value, one.empty(), Holder(one).slot.value)
    many = Slot(Array([1.0, 2.0]))
    print(many.value[1])
";
    assert_eq!(check_one(program), "");
}

/// A default list of the wrong length is an error on the class, and a default naming the
/// class's type parameter an undefined name, as the decorator stands outside the class; no
/// default then applies, so a bare name needs its arguments again.
#[test]
fn a_wrong_default_is_an_error_on_the_class() {
    let program = r"
@default_types(f64, i64)
class Pair[V](Struct):
    value: V


@default_types(list[W])
class Listed[W](Struct):
    value: W


def show(p: Pair):
    print(p.value)


def main():
    print(Pair[f64](1.0).value, Listed[f64](1.0).value)
";
    let expected = "\
error: undefined name `W`
 --> main.byn:6:21
  |
6 | @default_types(list[W])
  |                     ^ not defined in this scope

error: `@default_types` gives 2, but the class takes 1 type argument
 --> main.byn:1:1
  |
1 | @default_types(f64, i64)
  | ^^^^^^^^^^^^^^^^^^^^^^^^ one type per type parameter
  = note: name one type for each type parameter, in order, as `@default_types(f64)` on `class SkyCoord[V]`

error: `Pair` takes 1 type argument, found 0
  --> main.byn:11:13
   |
11 | def show(p: Pair):
   |             ^^^^ wrong number of arguments";
    assert_eq!(check_one(program), expected);
}

/// A default type that needs its own class's default is an error, directly, inside another
/// type or through another class (roadmap 1.9.493, issue #1798); each overflowed the
/// compiler's stack.
#[test]
fn a_default_that_names_its_own_class_is_refused() {
    let own = "\
@default_types(list[Slot])
class Slot[V](Struct):
    value: V
";
    assert_eq!(
        check_one(own),
        "\
error: the default type of `Slot` needs that default itself
 --> main.byn:1:21
  |
1 | @default_types(list[Slot])
  |                     ^^^^ no default yet
  = note: write the type arguments here, for example `Slot[f64]`"
    );
    let through_another = "\
@default_types(B)
class A[V](Struct):
    value: V

@default_types(A)
class B[V](Struct):
    value: V
";
    assert_eq!(
        check_one(through_another),
        "\
error: `B` takes 1 type argument, found 0
 --> main.byn:1:16
  |
1 | @default_types(B)
  |                ^ wrong number of arguments

error: `A` takes 1 type argument, found 0
 --> main.byn:5:16
  |
5 | @default_types(A)
  |                ^ wrong number of arguments"
    );
}
