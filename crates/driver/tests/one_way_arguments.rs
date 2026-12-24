//! Parameters that a call may pass only by position, before `/`, or only by name, after `*`, end to
//! end: programs go through every stage up to the type checker, and the diagnostics are compared
//! in full (issue #2707). That the calls Python takes run is tested in `build/one_way_arguments.rs`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline, which only lets a test start
/// it on its own line, is dropped.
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

/// A function's and a method's argument passed the way its definition rules out.
#[test]
fn calls_pass_each_argument_the_way_the_definition_says() {
    let program = r"
class Car(Struct):
    x: int

    def moved(self, by: int, /, *, twice: bool) -> int:
        return self.x + by


def less(a: int, /, b: int) -> int:
    return a - b


def main():
    print(less(a=5, b=2), less(b=2, a=5))
    print(Car(1).moved(2, True))
    print(Car(1).moved(by=2, twice=True))
";
    assert_eq!(
        check_one(program),
        r"error: `a` of `less` is passed by position only
  --> main.byn:13:16
   |
13 |     print(less(a=5, b=2), less(b=2, a=5))
   |                ^ passed by name
   = note: it stands before `/` in the definition: write the value alone, in its place among the arguments

error: `a` of `less` is passed by position only
  --> main.byn:13:37
   |
13 |     print(less(a=5, b=2), less(b=2, a=5))
   |                                     ^ passed by name
   = note: it stands before `/` in the definition: write the value alone, in its place among the arguments

error: `twice` of `moved` is passed by name only
  --> main.byn:14:27
   |
14 |     print(Car(1).moved(2, True))
   |                           ^^^^ passed by position
   = note: it stands after `*` in the definition: write `twice=` before the value

error: `by` of `moved` is passed by position only
  --> main.byn:15:24
   |
15 |     print(Car(1).moved(by=2, twice=True))
   |                        ^^ passed by name
   = note: it stands before `/` in the definition: write the value alone, in its place among the arguments"
    );
}

/// A trait's method implemented by one that refuses calls the trait's takes. One that takes more
/// is right.
#[test]
fn a_trait_method_takes_every_call_of_the_trait() {
    let program = r"
class Mover(Protocol):
    def move(self, by: int, fast: bool) -> int: ...

    def stop(self, after: int) -> int: ...

    def turn(self, *, by: int) -> int: ...


class Car(Struct, Mover):
    x: int

    def move(self, by: int, *, fast: bool) -> int:
        return self.x + by

    def stop(self, after: int, /) -> int:
        return self.x + after

    def turn(self, by: int) -> int:
        return self.x - by


def main():
    print(Car(1).move(2, fast=True))
";
    assert_eq!(
        check_one(program),
        r"error: `Car.move` does not take every call of `move` in the trait `Mover`
  --> main.byn:9:19
   |
 9 | class Car(Struct, Mover):
   |                   ^^^^^ the trait is named here
  ::: main.byn:12:9
   |
12 |     def move(self, by: int, *, fast: bool) -> int:
   |         ---- defined here
   = note: it takes `fast` by name only: write `*` in the trait's method too

error: `Car.stop` does not take every call of `stop` in the trait `Mover`
  --> main.byn:9:19
   |
 9 | class Car(Struct, Mover):
   |                   ^^^^^ the trait is named here
  ::: main.byn:15:9
   |
15 |     def stop(self, after: int, /) -> int:
   |         ---- defined here
   = note: it takes `after` by position only: write `/` in the trait's method too"
    );
}

/// A function kept as a value cannot be given its parameters after `*`.
#[test]
fn a_value_is_never_given_an_argument_by_name() {
    let program = r"
def less(a: int, *, b: int = 1) -> int:
    return a - b


def needs(a: int, *, b: int) -> int:
    return a - b


def two(g: Callable[[int, int], int]) -> int:
    return g(5, 2)


def main():
    print(two(less))
    g = less
    print(g(5, 2))
    h = needs
";
    assert_eq!(
        check_one(program),
        r"error: `g` has type `Callable[[i64, i64], i64]`, found `Callable[[i64, i64], i64]`
  --> main.byn:14:15
   |
14 |     print(two(less))
   |               ^^^^ type `Callable[[i64, i64], i64]`
   = note: `less` takes 1 of its parameters by name only, which a call of a value cannot give

error: `g` takes 1 argument, found 2
  --> main.byn:16:11
   |
16 |     print(g(5, 2))
   |           ^^^^^^^ too many arguments

error: `needs` needs `b` by name, so it cannot be used as a value
  --> main.byn:17:9
   |
17 |     h = needs
   |         ^^^^^ a function, not called
   = note: a call of a value passes every argument by position; use a function without `*` that calls this one"
    );
}
