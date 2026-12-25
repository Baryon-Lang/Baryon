//! Methods for one receiver type (decision 0087, roadmap 1.7.33): a generic struct's
//! `__init__`, method or property written `self: Box[f64]` exists only for `Box[f64]`, and an
//! `__init__` written that way decides the type arguments of the struct it builds. Also the
//! errors of a raising `__init__` called with the class's type arguments written (roadmap
//! 1.9.455). The rendered diagnostics are compared in full.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `text` as a one-file package and returns every diagnostic, rendered and joined by blank
/// lines. An empty string means the package is clean.
fn check(text: &str) -> String {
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

/// Generic code over `Box[V]` cannot use a name defined only for some receiver types, and a
/// class called with type arguments no `__init__` is written for is an error; one that is
/// written for them builds.
#[test]
fn a_name_for_other_receiver_types_is_missing() {
    let program = r#"
class Box[V](Struct):
    v: V

    def __init__(self: Box[f64], text: str):
        self.v = 1.0

    def __init__(self: Box[list[f64]], texts: list[str]):
        self.v = [1.0]

    @property
    def iso(self: Box[f64]) -> str:
        return "one"

    @property
    def iso(self: Box[list[f64]]) -> list[str]:
        return ["many"]


def show[V](b: Box[V]) -> str:
    return b.iso


def main():
    c = Box[i64](4)
    d = Box[f64]("x")
    print(d.v)
"#;
    assert_eq!(
        check(program),
        r"error: `Box[V]` has no field or method `iso`
  --> main.byn:20:12
   |
20 |     return b.iso
   |            ^^^^^ not defined on this struct
   = note: `iso` is defined only for `Box[f64]` and `Box[list[f64]]`, which cannot be chosen until the type arguments are known (decision 0087)

error: no `__init__` builds a `Box[i64]`
  --> main.byn:24:9
   |
24 |     c = Box[i64](4)
   |         ^^^^^^^^^^^ no `__init__` for this type
   = note: `__init__` is defined only for `Box[f64]` and `Box[list[f64]]` (decision 0087)"
    );
}

/// Overloads for one receiver type name it once in the note (roadmap 1.9.898, Neon's issue
/// #1356).
#[test]
fn overloads_for_one_receiver_type_name_it_once() {
    let program = r"
class Box[V](Struct):
    v: V

    def m(self: Box[f64], x: i64) -> f64:
        return self.v + float(x)

    def m(self: Box[f64], s: str) -> f64:
        return self.v + float(len(s))


def main():
    b = Box[i64](1)
    print(b.m(2))
";
    assert_eq!(
        check(program),
        r"error: `Box[i64]` has no field or method `m`
  --> main.byn:13:11
   |
13 |     print(b.m(2))
   |           ^^^ not defined on this struct
   = note: `m` is defined only for `Box[f64]` (decision 0087)"
    );
}

/// A receiver with a type parameter in it is not built yet; two definitions clash when they
/// exist for one receiver type, counting one for every type, and take the same parameter types
/// or are properties. Definitions for different receiver types do not clash.
#[test]
fn definitions_clash_only_for_one_receiver_type() {
    let program = r#"
class Pair[A, B](Struct):
    a: A
    b: B

    def first(self: Pair[f64, list[B]]) -> f64:
        return 1.0


class Box[V](Struct):
    v: V

    def scaled(self: Box[f64], k: f64) -> f64:
        return self.v * k

    def scaled(self: Box[f64], m: f64) -> f64:
        return self.v * m

    def scaled(self: Box[list[f64]], k: f64) -> f64:
        return k

    def scaled(self, k: f64) -> f64:
        return k

    @property
    def iso(self: Box[f64]) -> str:
        return "one"

    @property
    def iso(self) -> str:
        return "any"


def main():
    print(Box(1.0).v)
"#;
    assert_eq!(
        check(program),
        r"error: a receiver writes a type, or the class's own type parameter in its place
 --> main.byn:5:21
  |
5 |     def first(self: Pair[f64, list[B]]) -> f64:
  |                     ^^^^^^^^^^^^^^^^^^ another type parameter in the receiver
  = note: write `self` alone for every type, or one type, as `self: Box[f64]` (decisions 0087 and 0124)

error: `iso` is defined twice in `Box`
  --> main.byn:29:9
   |
29 |     def iso(self) -> str:
   |         ^^^ defined again
  ::: main.byn:25:9
   |
25 |     def iso(self: Box[f64]) -> str:
   |         --- first here
   = note: a property is read without parentheses, so its name has one definition for each receiver type (decisions 0083, 0086 and 0087)

error: `Box` defines `scaled` twice with the same parameter types
  --> main.byn:15:9
   |
15 |     def scaled(self: Box[f64], m: f64) -> f64:
   |         ^^^^^^ defined again
  ::: main.byn:12:9
   |
12 |     def scaled(self: Box[f64], k: f64) -> f64:
   |         ------ first here
   = note: each definition for a receiver type, and each for every type, takes different parameter types, so the compiler can pick one by its arguments (decisions 0086 and 0087)

error: `Box` defines `scaled` twice with the same parameter types
  --> main.byn:21:9
   |
21 |     def scaled(self, k: f64) -> f64:
   |         ^^^^^^ defined again
  ::: main.byn:12:9
   |
12 |     def scaled(self: Box[f64], k: f64) -> f64:
   |         ------ first here
   = note: each definition for a receiver type, and each for every type, takes different parameter types, so the compiler can pick one by its arguments (decisions 0086 and 0087)"
    );
}

/// `Box[f64](1.0)` whose `__init__` raises can fail, as `Box(1.0)` can (roadmap 1.9.455):
/// before, the written type arguments dropped the errors, so nothing had to handle them.
#[test]
fn a_raising_init_raises_with_written_type_arguments() {
    let program = r"
class Bad(Exception):
    pass


class Box[V](Struct):
    v: V

    def __init__(self, v: Owned[V]) -> Raises[None, Bad]:
        self.v = v


def main():
    b = Box[f64](1.0)
    print(b.v)
";
    assert_eq!(
        check(program),
        r"error: `Box[f64]` can fail with `Bad`, which is not handled here
  --> main.byn:13:9
   |
13 |     b = Box[f64](1.0)
   |         ^^^^^^^^^^^^^ can fail with `Bad`
   = note: catch it with `try:` and `except Bad:`, or let it pass on by declaring `-> Raises[None, Bad]`"
    );
}

/// A function of a class counts its first parameter, having no `self` (issue #2186, roadmap
/// 1.9.2121), so only two with every type the same clash; and a value has no function of its
/// class to call.
#[test]
fn class_functions_clash_with_every_parameter_the_same() {
    let program = r"
class Image(Struct):
    width: int

    def make(width: int) -> Image:
        return Image(width)

    def make(name: str) -> Image:
        return Image(len(name))

    def make(other: int) -> Image:
        return Image(-other)


def main():
    print(Image(1).make(2).width)
";
    assert_eq!(
        check(program),
        r"error: `make` cannot be called on a `Image`
  --> main.byn:15:11
   |
15 |     print(Image(1).make(2).width)
   |           ^^^^^^^^^^^^^ `width` takes a `i64`
   = note: a method called through a value takes it as its first parameter; call this one through the class, `Image.make(...)`, or make its first parameter `self`

error: `Image` defines `make` twice with the same parameter types
  --> main.byn:10:9
   |
10 |     def make(other: int) -> Image:
   |         ^^^^ defined again
  ::: main.byn:4:9
   |
 4 |     def make(width: int) -> Image:
   |         ---- first here
   = note: each definition of a method takes different parameter types, so the compiler can pick one by its arguments (decision 0086)"
    );
}

/// A class function whose first parameter is another generic struct is no method for one receiver
/// type: that struct is an argument, which chooses among the definitions as any other does (issue
/// #3407).
#[test]
fn a_class_function_may_take_another_generic_struct() {
    let program = r"
class Point[V](Struct, Copy):
    x: V
    y: V


@default_types(f64)
class Polar[V](Struct, Copy):
    r: V

    def of(point: Point[f64]) -> Polar[f64]:
        return Polar(point.x + point.y)

    def of(point: Point[int]) -> Polar[int]:
        return Polar(point.x * point.y)


def main():
    real: Polar[f64] = Polar.of(Point(1.5, 2.0))
    whole: Polar[int] = Polar.of(Point(3, 4))
    print(real, whole)
";
    assert_eq!(check(program), "");
}
