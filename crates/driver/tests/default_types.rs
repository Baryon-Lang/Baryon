//! Default type arguments, `@default_types(f64)` on a generic class (card 182, decision 0091,
//! roadmap 1.7.35): a bare class name in an annotation, a function called through the class
//! and a constructor whose arguments leave a type parameter open take the default, while a
//! constructor whose arguments fix it keeps what they say, within the class's bounds.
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

/// The class whose bounds the calls of [`the_type_arguments_a_call_fixes_keep_their_bounds`]
/// break, and a trait to bound by.
const BOUNDED: &str = "\
class Shape(Protocol):
    def area(self) -> f64: ...


@default_types(f64, i64)
class Two[A: Copy, B](Struct):
    a: list[A]
    bs: list[B]

    def __init__(self, a: list[A], bs: list[B] = []):
        self.a = a.copy()
        self.bs = bs.copy()

    def of(a: list[A], n: i64) -> i64:
        return len(a) + n


@default_types(f64, i64)
class Number2[A: Number, B](Struct):
    a: A
    bs: list[B]

    def __init__(self, a: A):
        self.a = a
        self.bs = []


class Square(Struct, Copy, Shape):
    def area(self) -> f64:
        return 1.0


@default_types(Square, i64)
class Drawn[A: Shape, B](Struct):
    shapes: list[A]
    bs: list[B]

    def __init__(self, shapes: Owned[list[A]]):
        self.shapes = shapes
        self.bs = []


";

/// The type arguments a call's arguments fix are checked against their bounds when a default
/// fills the others (roadmap 1.9.2014, issue #1905): nothing compared them, so a `list[str]`
/// built a class bound by `Copy`, whose list was copied bit for bit and freed twice. So for an
/// `__init__` that leaves the other open whatever it is given, or given `[]`, for a class
/// function, and under `Number` and a user's trait.
#[test]
fn the_type_arguments_a_call_fixes_keep_their_bounds() {
    let refused = |call: &str, callee: &str, bound: &str, found: &str, note: &str| {
        let program = format!("{BOUNDED}def main():\n    xs = [\"a\"]\n    y = {call}\n");
        let line = program.lines().count();
        let expected = format!(
            "error: `{callee}` needs `A` to be a `{bound}`, found `{found}`\n  \
             --> main.byn:{line}:9\n   |\n{line} |     y = {call}\n   |         \
             {} bound not satisfied{note}",
            "^".repeat(call.len())
        );
        assert_eq!(check_one(&program), expected);
    };
    refused("Two(xs)", "Two", "Copy", "str", "");
    refused("Two(xs, [])", "Two", "Copy", "str", "");
    refused("Two(bs=[], a=xs)", "Two", "Copy", "str", "");
    refused("Two.of(xs, 1)", "of", "Copy", "str", "");
    refused("Number2(\"a\")", "Number2", "Number", "str", "");
    refused(
        "Drawn([1.5])",
        "Drawn",
        "Shape",
        "f64",
        "\n   = note: a type has a trait only by naming it among its bases: \
         `class Particle(Struct, Shape)`",
    );
    refused(
        "Drawn([[Square()]])",
        "Drawn",
        "Shape",
        "list[Square]",
        "\n   = note: this takes one `Shape`, and a list holds several: call it for each, as in \
         `[f(x) for x in items]`",
    );
    let allowed = "\
def main():
    print(len(Two([1, 2]).a), Two.of([True], 1), Number2(2).a, len(Drawn([Square()]).shapes))
";
    assert_eq!(check_one(&format!("{BOUNDED}{allowed}")), "");
}

/// A default that breaks its own parameter's bound is an error on the class (roadmap 1.9.2014,
/// issue #1905): `Z(1)` was built with it, and freed its text twice.
#[test]
fn a_default_that_breaks_its_bound_is_an_error_on_the_class() {
    let program = "\
@default_types(f64, list[str])
class Z[A: Float, B: Copy](Struct):
    n: i64

    def __init__(self, n: i64):
        self.n = n


def main():
    print(Z(1).n)
";
    let expected = "\
error: `Z` needs `B` to be a `Copy`, found `list[str]`
 --> main.byn:1:21
  |
1 | @default_types(f64, list[str])
  |                     ^^^^^^^^^ bound not satisfied";
    assert_eq!(check_one(program), expected);
}

/// A call the defaults complete checks its arguments once, so a call nested 40 deep in them
/// is checked 40 times (roadmap 1.9.2015, issue #1906): checked twice at each level, 22 levels
/// took over 20 seconds. So for one open type parameter, one beside another the arguments fix,
/// and a class function.
#[test]
fn nested_calls_the_defaults_complete_are_checked_once() {
    let classes = "\
@default_types(f64)
class One[B](Struct):
    n: i64
    bs: list[B]

    def __init__(self, n: i64):
        self.n = n
        self.bs = []

    def next(n: i64) -> i64:
        return n + 1


@default_types(f64, f64)
class Two[A, B](Struct):
    a: A
    n: i64
    bs: list[B]

    def __init__(self, a: Owned[A], n: i64):
        self.a = a
        self.n = n
        self.bs = []


";
    let nested = |open: &str, close: &str| {
        let calls = format!("{}1{}", open.repeat(40), close.repeat(40));
        format!("    print({calls})\n")
    };
    let program = format!(
        "{classes}def main():\n{}{}{}",
        nested("One(", ").n"),
        nested("Two(1.5, ", ").n"),
        nested("One.next(", ")")
    );
    assert_eq!(check_one(&program), "");
}
