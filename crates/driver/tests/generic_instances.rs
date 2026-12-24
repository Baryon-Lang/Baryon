//! What a type parameter's bound allows, and what is judged where a call fixes the parameter
//! (language reference, "Generics", roadmap 1.7.32): the errors inside a generic function, which
//! name the bound to write, and the ones at a call, which show the form in the function beside
//! it. The programs that build are in `build/generic_instances.rs`.

use driver::Session;

/// Checks the files `files`, by name and text, and returns every diagnostic, rendered and joined
/// by blank lines.
fn check(files: &[(&str, &str)]) -> String {
    let mut session = Session::new();
    for (name, text) in files {
        if let Err(error) = session.add_file(*name, *text) {
            return error.to_string();
        }
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The first line of every error of a program that is `function` alone.
fn headlines(function: &str) -> Vec<String> {
    check(&[("main.byn", function)])
        .lines()
        .filter_map(|line| line.strip_prefix("error: "))
        .map(str::to_owned)
        .collect()
}

/// A form that a bound does not promise is an error in the function, called or not, and names
/// the bound to write. Before, each passed the check and stopped the build.
#[test]
fn a_form_outside_the_bound_is_an_error_in_the_function() {
    assert_eq!(
        check(&[(
            "main.byn",
            "\
def size[T](x: T) -> T:
    return abs(x)


def smaller[T](a: T, b: T) -> T:
    return min(a, b)


def ordered[T: Copy](xs: list[T]) -> list[T]:
    return sorted(xs)


def walk[T](x: T):
    for item in x:
        print(1)


def half[T: Number](a: T, b: T) -> T:
    return a / b
"
        )]),
        "\
error: `abs` needs a number, which `T` does not promise
 --> main.byn:2:16
  |
2 |     return abs(x)
  |                ^ not allowed by the bound
  = note: bound the type parameter: `[T: Number]`

error: `min` needs an order, which `T` does not promise
 --> main.byn:6:16
  |
6 |     return min(a, b)
  |                ^ not allowed by the bound
  = note: bound the type parameter by `Number` or `Float`: `[T: Number]`

error: `sorted` needs an order, which `T` does not promise
  --> main.byn:10:19
   |
10 |     return sorted(xs)
   |                   ^^ not allowed by the bound
   = note: bound the type parameter by `Number` or `Float`: `[T: Number]`

error: a `for` loop needs a sequence, which `T` does not promise
  --> main.byn:14:17
   |
14 |     for item in x:
   |                 ^ not allowed by the bound
   = note: take the sequence as one: `values: list[T]`

error: `/` of two `T` values is not a `T` where that is a whole number
  --> main.byn:19:12
   |
19 |     return a / b
   |            ^^^^^ not allowed by the bound
   = note: bound the type parameter by `Float`, `[T: Float]`, or divide with `//`"
    );
}

/// The same rule for the other built-ins that need an order or a sequence, and for `/=`.
#[test]
fn every_such_built_in_follows_the_bound() {
    for (function, message) in [
        (
            "def f[T](xs: list[T]) -> T:\n    return max(xs)\n",
            "`max` needs an order, which `T` does not promise",
        ),
        (
            "def f[T: Copy](a: T, b: T) -> T:\n    return max(a, b)\n",
            "`max` needs an order, which `T` does not promise",
        ),
        (
            "def f[T: Copy](xs: list[T]) -> T | None:\n    return min(xs, default=None)\n",
            "`min` needs an order, which `T` does not promise",
        ),
        (
            "def f[T: Copy](a: T) -> int:\n    return max([(a, 1), (a, 2)])[1]\n",
            "`max` needs an order, which `T` does not promise",
        ),
        (
            "def f[T](xs: InOut[list[T]]):\n    xs.sort()\n",
            "`list.sort` needs an order, which `T` does not promise",
        ),
        (
            "def f[T](x: T) -> list[int]:\n    return list(x)\n",
            "`list` needs a sequence, which `T` does not promise",
        ),
        (
            "def f[T](x: T) -> int:\n    return sum(x)\n",
            "`sum` needs a sequence, which `T` does not promise",
        ),
        (
            "def f[T](x: T) -> int:\n    return min(x)\n",
            "`min` needs a sequence, which `T` does not promise",
        ),
        (
            "def f[T: Number](a: T, b: T) -> T:\n    c = a\n    c /= b\n    return c\n",
            "`/` of two `T` values is not a `T` where that is a whole number",
        ),
        (
            "def f[T: Number](a: T) -> T:\n    return a / 2\n",
            "`/` of two `T` values is not a `T` where that is a whole number",
        ),
    ] {
        assert_eq!(headlines(function), [message], "{function}");
    }
}

/// A form that some type of the bound lacks is an error at the call that makes the parameter
/// that type, with the form beside it, in another file too.
#[test]
fn a_form_a_type_lacks_is_an_error_at_the_call() {
    assert_eq!(
        check(&[
            (
                "main.byn",
                "\
from tools import largest


class Point(Struct):
    x: int


def same[T](a: T, b: T) -> bool:
    return a == b


def main():
    print(largest([1, 2]), same(1, 1))
    print(largest([1j, 2j]))
    print(same(Point(1), Point(1)))
"
            ),
            (
                "tools.byn",
                "\
def largest[T: Number](xs: list[T]) -> T:
    return max(xs)
"
            )
        ]),
        "\
error: `largest` cannot take `complex128` as its `T`: `max` is not defined on complex numbers
  --> main.byn:14:11
   |
14 |     print(largest([1j, 2j]))
   |           ^^^^^^^^^^^^^^^^^ called here
  ::: tools.byn:2:16
   |
 2 |     return max(xs)
   |                -- complex numbers
   = note: complex numbers have no order; compare their moduli with `abs(z)`

error: `same` cannot take `Point` as its `T`: `==` cannot compare `Point` and `Point`
  --> main.byn:15:11
   |
15 |     print(same(Point(1), Point(1)))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^ called here
  ::: main.byn:9:13
   |
 9 |     return a == b
   |             ----- no such operation
   = note: `Point` defines no `__eq__` that takes `Point`"
    );
}

/// The error is at the call the program can change when one generic function calls another, and
/// for a method of a generic struct; a function that calls itself is judged once.
#[test]
fn a_call_is_followed_through_generic_functions() {
    assert_eq!(
        check(&[(
            "main.byn",
            "\
class Samples[T: Number](Struct):
    values: list[T]

    def top(self) -> T:
        return max(self.values)


def below[T: Number](a: T, b: T) -> bool:
    return a < b


def rising[T: Number](xs: list[T], i: int) -> bool:
    if i + 1 >= len(xs):
        return True
    return below(xs[i], xs[i + 1]) and rising(xs, i + 1)


def main():
    print(rising([1, 2], 0), Samples([1.5]).top())
    print(rising([1j], 0))
    print(Samples([1j]).top())
"
        )]),
        "\
error: `rising` cannot take `complex128` as its `T`: `<` cannot order `complex128` values
  --> main.byn:20:11
   |
20 |     print(rising([1j], 0))
   |           ^^^^^^^^^^^^^^^ called here
  ::: main.byn:9:13
   |
 9 |     return a < b
   |             ---- no order

error: `top` cannot take `complex128` as its `T`: `max` is not defined on complex numbers
  --> main.byn:21:11
   |
21 |     print(Samples([1j]).top())
   |           ^^^^^^^^^^^^^^^^^^^ called here
  ::: main.byn:5:20
   |
 5 |         return max(self.values)
   |                    ----------- complex numbers
   = note: complex numbers have no order; compare their moduli with `abs(z)`"
    );
}

/// Under `Number`, what complex numbers lack is an error where a call passes one: each form
/// alone, with the message of the same form on a complex number.
#[test]
fn what_complex_numbers_lack_is_an_error_at_the_call() {
    for (body, message) in [
        ("x // x", "`//` is not defined on complex numbers"),
        ("x % x", "`%` is not defined on complex numbers"),
        ("min(x, x)", "`min` is not defined on complex numbers"),
        (
            "sorted([x])[0]",
            "`sorted` is not defined on complex numbers",
        ),
        (
            "Array([x]).max()",
            "`max` is not defined on complex numbers",
        ),
        ("divmod(x, x)[0]", "`//` is not defined on complex numbers"),
        ("abs(x)", "`abs` of a `complex128` value is an `f64`"),
    ] {
        let program = format!(
            "def f[T: Number](x: T) -> T:\n    return {body}\n\n\n\
             def main():\n    print(f(2), f(2.5))\n    print(f(1j))\n"
        );
        assert_eq!(
            headlines(&program),
            [format!(
                "`f` cannot take `complex128` as its `T`: {message}"
            )],
            "{body}"
        );
    }
}

/// `T(y)` of a complex `y` into a real `T`, and a width on a value whose type takes none, are
/// errors at the call, where Python raises `TypeError` when the line runs. Before, they stopped
/// the build with an error that named no call (roadmap 1.9.450, Neon's issue #1211).
#[test]
fn a_conversion_and_a_width_are_judged_at_the_call() {
    assert_eq!(
        check(&[(
            "main.byn",
            "\
def converted[T: Number, U: Number](y: U, like: T) -> T:
    return T(y)


def padded[T](x: T) -> str:
    return f\"[{x:>12}]\"


def main():
    print(converted(1j, 1j), converted(2, 1.0), padded(3), padded(\"a\"))
    print(converted(1j, 1.0))
    print(padded([1, 2]))
"
        )]),
        "\
error: `converted` cannot take `f64` as its `T` and `complex128` as its `U`: `T(...)` converts \
a real number, found `complex128`
  --> main.byn:11:11
   |
11 |     print(converted(1j, 1.0))
   |           ^^^^^^^^^^^^^^^^^^ called here
  ::: main.byn:2:14
   |
 2 |     return T(y)
   |              - not a real number
   = note: an integer or a float of any width converts to a type parameter

error: `padded` cannot take `list[i64]` as its `T`: a value of type `list[i64]` takes no format \
specification
  --> main.byn:12:11
   |
12 |     print(padded([1, 2]))
   |           ^^^^^^^^^^^^^^ called here
  ::: main.byn:6:18
   |
 6 |     return f\"[{x:>12}]\"
   |                  --- a format specification"
    );
}

/// An error in the generic function itself is reported there alone, not again at its calls.
#[test]
fn an_error_in_the_function_is_reported_once() {
    assert_eq!(
        headlines(
            "def f[T](a: T, b: T) -> bool:\n    return a < b\n\n\n\
             def main():\n    print(f(1, 2), f(1j, 2j))\n"
        ),
        ["`<` cannot order `T` values"]
    );
}

/// `min` and `max` of an array of complex numbers are errors, as `min(z, w)` is. Before, they
/// passed the check and stopped the build.
#[test]
fn an_array_of_complex_numbers_has_no_smallest_element() {
    assert_eq!(
        check(&[(
            "main.byn",
            "def main():\n    a = Array([1j, 2j])\n    print(a.min(), a.max(axis=0))\n"
        )]),
        "\
error: `min` is not defined on complex numbers
 --> main.byn:3:11
  |
3 |     print(a.min(), a.max(axis=0))
  |           ^^^^^^^ a complex array
  = note: complex numbers have no order; compare the moduli, `abs(z)` of each element

error: `max` is not defined on complex numbers
 --> main.byn:3:20
  |
3 |     print(a.min(), a.max(axis=0))
  |                    ^^^^^^^^^^^^^ a complex array
  = note: complex numbers have no order; compare the moduli, `abs(z)` of each element"
    );
}
