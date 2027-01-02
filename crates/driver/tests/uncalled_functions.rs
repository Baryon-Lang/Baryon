//! A function that is not called where a value is meant, `2.0 * area`, and an attribute of a type
//! where a type is meant, `f64.T`. Both passed `baryon check` and stopped the build with a message
//! about the compiler instead of the program.

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean.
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

/// The messages of `check`, without the lines of the program that they show.
fn messages(text: &str) -> Vec<String> {
    let shown = check(text);
    let errors = shown
        .lines()
        .filter_map(|line| line.strip_prefix("error: "));
    errors.map(str::to_owned).collect()
}

/// An operator takes what a function gives and not the function, and the note shows the call. So
/// does one on a list, an array or a `Callable` parameter, and `-`, which has one operand.
#[test]
fn an_operator_takes_no_function() {
    assert_eq!(
        check(
            "def half(x: f64) -> f64:
    return x / 2.0


def main():
    print(2.0 * half)
"
        ),
        "\
error: `*` cannot combine `f64` and `Callable[[f64], f64]`
 --> main.byn:6:11
  |
6 |     print(2.0 * half)
  |           ^^^^^^^^^^ no such operation
  = note: a function has to be called to give a value: `f(x)`, not `f`"
    );
    assert_eq!(
        messages(
            "def half(x: f64) -> f64:
    return x / 2.0


def twice(f: Callable[[f64], f64], x: f64) -> f64:
    return f + x


def mapped[T](f: Callable[[T], T], x: T) -> bool:
    print(f + 1)
    return True


def main():
    values = Array([1.0, 2.0])
    total = values[0]
    total += half
    print(half - 1, values * half, [1, 2] + half, -half)
    print(twice(half, 1.0), mapped(half, 1.0))
"
        ),
        [
            "`+` cannot combine `f64` and `Callable[[f64], f64]`",
            "`-` cannot combine `Callable[[f64], f64]` and `i64`",
            "`*` cannot combine `Array[f64, 1]` and `Callable[[f64], f64]`",
            "`+` cannot combine `list[i64]` and `Callable[[f64], f64]`",
            "`-` does not apply to `Callable[[f64], f64]`",
            "`twice` cannot be used: `+` cannot combine `Callable[[f64], f64]` and `f64`",
            "`mapped` cannot be used: `+` cannot combine `Callable[[T], T]` and `i64`",
        ]
    );
}

/// `in` looks for no function, which nothing compares, and in none. Only in a list of numbers it
/// does: 1.0.0 builds that, and a program that it builds keeps building.
#[test]
fn a_function_is_not_looked_for() {
    assert_eq!(
        messages(
            "def half(x: f64) -> f64:
    return x / 2.0


def main():
    print(half in [1.0], half not in [1], half in (1, 2.0), half in \"half\", 1.0 in half)
    print([1.0].index(half))
"
        ),
        [
            "`in` cannot compare functions yet",
            "`in` cannot compare functions yet",
            "`in` needs a list, dict, tuple, text or array, found `Callable[[f64], f64]`",
            "`index` cannot compare functions yet",
        ]
    );
}

/// A function has no methods, `copy` included.
#[test]
fn a_function_has_no_methods() {
    assert_eq!(
        messages(
            "def half(x: f64) -> f64:
    return x / 2.0


def kept(f: Callable[[f64], f64]):
    print(f.sum())


def main():
    handed = half
    print(handed.copy())
    kept(half)
"
        ),
        [
            "`Callable[[f64], f64]` has no method `copy`",
            "`kept` cannot be used: `Callable[[f64], f64]` has no method `sum`",
        ]
    );
}

/// A built-in function is no value to an overloaded function of the library either.
#[test]
fn an_overloaded_function_takes_no_built_in_function() {
    assert_eq!(
        messages(
            "from stats import percentile


def main():
    print(percentile(range, 16.0))
"
        ),
        ["the built-in name `range` cannot be used as a value yet"]
    );
}

/// An attribute of a built-in type, a class or a type parameter names no type, alone, inside
/// another type and with arguments of its own. One of a module is looked up there, as before.
#[test]
fn an_attribute_of_a_type_is_no_type() {
    assert_eq!(
        check(
            "import random


class Point(Struct):
    x: f64


def first(a: str.Item, b: list[Point.x], c: f64.T[3]) -> random.Philox:
    return random.Philox(1)


def second[T](a: T, b: T.Item):
    print(1)


def main():
    count: int.x = 3
    second(1, 2)
"
        ),
        "\
error: this is not a type
 --> main.byn:8:14
  |
8 | def first(a: str.Item, b: list[Point.x], c: f64.T[3]) -> random.Philox:
  |              ^^^^^^^^ expected a type
  = note: a type is a name such as `f64` or `Particle`, or one built from them, such as `Array[f64, 1]`

error: this is not a type
 --> main.byn:8:32
  |
8 | def first(a: str.Item, b: list[Point.x], c: f64.T[3]) -> random.Philox:
  |                                ^^^^^^^ expected a type
  = note: a type is a name such as `f64` or `Particle`, or one built from them, such as `Array[f64, 1]`

error: this is not a type
 --> main.byn:8:45
  |
8 | def first(a: str.Item, b: list[Point.x], c: f64.T[3]) -> random.Philox:
  |                                             ^^^^^^^^ expected a type
  = note: a type is a name such as `f64` or `Particle`, or one built from them, such as `Array[f64, 1]`

error: this is not a type
  --> main.byn:17:12
   |
17 |     count: int.x = 3
   |            ^^^^^ expected a type
   = note: a type is a name such as `f64` or `Particle`, or one built from them, such as `Array[f64, 1]`

error: `second` cannot be used: this is not a type
  --> main.byn:18:5
   |
18 |     second(1, 2)
   |     ^^^^^^ used here
  ::: main.byn:12:24
   |
12 | def second[T](a: T, b: T.Item):
   |                        ------ expected a type
   = note: a type is a name such as `f64` or `Particle`, or one built from them, such as `Array[f64, 1]`"
    );
}

/// `Exception` and `Self` are called in Python, and no later stage builds that yet. A name that
/// stands in types, in the bases of a class or before a function makes no value (roadmap 1.9.2281,
/// issue #4011).
#[test]
fn a_call_of_a_name_that_makes_no_value() {
    assert_eq!(
        check(
            "def main():
    raise Exception(\"bad\")
"
        ),
        "\
error: `Exception(...)` is not built yet
 --> main.byn:2:11
  |
2 |     raise Exception(\"bad\")
  |           ^^^^^^^^^^^^^^^^ not built yet
  = note: write a class that says what went wrong, `ValueError(\"...\")` or one of your own"
    );
    assert_eq!(
        messages(
            "class Point(Struct):
    x: f64

    def doubled(self) -> Point:
        return Self(2.0 * self.x)


def main():
    table = [1, 2]
    print(Raises(table), Hashable(table), property(table), unsafe(table))
    print(File(table))
"
        ),
        [
            "`Self(...)` is not built yet",
            "`Raises(...)` makes no value",
            "`Hashable(...)` makes no value",
            "`property(...)` makes no value",
            "`unsafe(...)` makes no value",
            "`File(...)` makes no value",
        ]
    );
}
