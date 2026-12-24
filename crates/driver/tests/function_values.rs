//! Function values that cannot be shown or compared yet (issue #928): `print(f)`, `str(f)` and
//! `f"{f}"` with `f` a function, or a tuple that holds one, and `f == sq`. A function's text is
//! not built, so printing one printed `None`, and the backend could not build `==` on two. And
//! a `Callable` parameter, which cannot be given another function (issue #1552), and a
//! `Callable` parameter's default function, which must fit it (roadmap 1.7.36).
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

/// Each way a program shows or compares a function is an error at the function; a call of
/// it, `f(2.0) == sq(2.0)`, is not.
#[test]
fn a_function_is_not_shown_or_compared() {
    let program = r#"
def sq(x: f64) -> f64:
    return x * x


def show(f: Callable[[f64], f64]) -> str:
    print(f)
    return f"{f}"


def main():
    f = sq
    print(f)
    print(sq, 1)
    print(f"{f}")
    print(str(sq))
    print(show(sq))
    print(f == sq, f != sq)
    print(f(2.0) == sq(2.0))
    t = (sq, 1)
    print(t)
"#;
    assert_eq!(check_one(program), FUNCTIONS);
}

/// What [`a_function_is_not_shown_or_compared`] reports.
const FUNCTIONS: &str = r#"error: a function cannot be shown yet
 --> main.byn:6:11
  |
6 |     print(f)
  |           ^ a function
  = note: a function has no text yet (decision 0026); show what it computes, or its name as text

error: a function cannot be shown yet
 --> main.byn:7:15
  |
7 |     return f"{f}"
  |               ^ a function
  = note: a function has no text yet (decision 0026); show what it computes, or its name as text

error: a function cannot be shown yet
  --> main.byn:12:11
   |
12 |     print(f)
   |           ^ a function
   = note: a function has no text yet (decision 0026); show what it computes, or its name as text

error: a function cannot be shown yet
  --> main.byn:13:11
   |
13 |     print(sq, 1)
   |           ^^ a function
   = note: a function has no text yet (decision 0026); show what it computes, or its name as text

error: a function cannot be shown yet
  --> main.byn:14:14
   |
14 |     print(f"{f}")
   |              ^ a function
   = note: a function has no text yet (decision 0026); show what it computes, or its name as text

error: a function cannot be shown yet
  --> main.byn:15:15
   |
15 |     print(str(sq))
   |               ^^ a function
   = note: a function has no text yet (decision 0026); show what it computes, or its name as text

error: `==` cannot compare functions yet
  --> main.byn:17:12
   |
17 |     print(f == sq, f != sq)
   |            ^^^^^^ a function
   = note: which function a name holds is known when compiling (decision 0026)

error: `!=` cannot compare functions yet
  --> main.byn:17:21
   |
17 |     print(f == sq, f != sq)
   |                     ^^^^^^ a function
   = note: which function a name holds is known when compiling (decision 0026)

error: a function cannot be shown yet
  --> main.byn:20:11
   |
20 |     print(t)
   |           ^ a function
   = note: a function has no text yet (decision 0026); show what it computes, or its name as text"#;

/// A `Callable` parameter holds the function passed for it, so assigning it another function
/// or `Callable` is an error (roadmap 1.9.1134, Neon's issue #1552): each instance calls the
/// function passed, so `f(3.0)` after `f = g` still called it. A local that copies the
/// parameter may be read as before.
#[test]
fn a_callable_parameter_is_not_reassigned() {
    let program = r"
def sq(x: f64) -> f64:
    return x * x


def cube(x: f64) -> f64:
    return x * x * x


def pick(f: Callable[[f64], f64], g: Callable[[f64], f64], flag: bool) -> f64:
    if flag:
        f = g
    h = f
    return h(3.0)


def other(f: Callable[[f64], f64]) -> f64:
    f = cube
    return f(2.0)


def main():
    print(pick(sq, cube, True), other(sq))
";
    assert_eq!(
        check_one(program),
        "\
error: `f` is a `Callable` parameter, so it cannot be reassigned
  --> main.byn:11:13
   |
11 |         f = g
   |             ^ another function
   = note: a `Callable` parameter holds the function passed for it for the whole call, compiled into the code that calls it (decision 0026); give the new value another name

error: `f` is a `Callable` parameter, so it cannot be reassigned
  --> main.byn:17:9
   |
17 |     f = cube
   |         ^^^^ another function
   = note: a `Callable` parameter holds the function passed for it for the whole call, compiled into the code that calls it (decision 0026); give the new value another name"
    );
}

/// A `Callable` parameter's default function must fit the `Callable`, as an argument must (the
/// decision 0026 amendment of 2026-12-20, roadmap 1.7.36): the error is at the default.
#[test]
fn a_default_function_must_fit_its_callable() {
    let program = r"
def com(data: Array[f64, 1]) -> f64:
    return data.sum()


def centroid(data: Array[f64, 1], func: Callable[[Array[f64, 1], f64], f64] = com) -> f64:
    return func(data, 1.0)


def main():
    print(centroid(Array([1.0])))
";
    assert_eq!(
        check_one(program),
        "\
error: expected `Callable[[Array[f64, 1], f64], f64]`, found `Callable[[Array[f64, 1]], f64]`
 --> main.byn:5:79
  |
5 | def centroid(data: Array[f64, 1], func: Callable[[Array[f64, 1], f64], f64] = com) -> f64:
  |                                                                               ^^^ the \
parameter's type is `Callable[[Array[f64, 1], f64], f64]`"
    );
}

/// A function fits a shorter `Callable` only when every parameter left out has a default and
/// is not `InOut` (card 201, roadmap 1.7.36). One that can raise fits a `Callable` that raises
/// the same (roadmap 1.7.49) and no other. Otherwise the error shows both signatures, the
/// function's whole one.
#[test]
fn a_function_fits_a_shorter_callable_only_with_plain_defaults() {
    let program = r#"
def needs(x: f64, k: f64) -> f64:
    return x * k


def changes(x: f64, xs: InOut[list[f64]] = [1.0]) -> f64:
    return x


def fails(x: f64, k: f64 = 1.0) -> Raises[f64, ValueError]:
    if k == 0.0:
        raise ValueError("k is zero")
    return x


def apply(f: Callable[[f64], f64]) -> f64:
    return f(1.0)


def guarded(f: Callable[[f64], Raises[f64, ValueError]]) -> Raises[f64, ValueError]:
    return f(1.0)


def main():
    print(apply(needs), apply(changes))
    print(apply(fails))
    try:
        print(guarded(fails))
    except ValueError:
        pass
"#;
    assert_eq!(
        check_one(program),
        "\
error: `f` has type `Callable[[f64], f64]`, found `Callable[[f64, f64], f64]`
  --> main.byn:24:17
   |
24 |     print(apply(needs), apply(changes))
   |                 ^^^^^ type `Callable[[f64, f64], f64]`

error: `f` has type `Callable[[f64], f64]`, found `Callable[[f64, InOut[list[f64]]], f64]`
  --> main.byn:24:31
   |
24 |     print(apply(needs), apply(changes))
   |                               ^^^^^^^ type `Callable[[f64, InOut[list[f64]]], f64]`

error: `f` has type `Callable[[f64], f64]`, found `Callable[[f64, f64], \
Raises[f64, ValueError]]`
  --> main.byn:25:17
   |
25 |     print(apply(fails))
   |                 ^^^^^ type `Callable[[f64, f64], Raises[f64, ValueError]]`
   = note: it can raise `ValueError`, which this `Callable` cannot: pass a function that makes \
the call under `try:` and returns a value under `except ValueError:`"
    );
}

/// A function that can raise, or a `lambda` that calls one, given to a `Callable` whose result is
/// a type parameter is the mismatch it is where the result is `int`: the type parameter is the
/// value alone. It once stood for the whole `Raises[int, Failed]`, and the build wrote past the
/// value's place on the stack (issue #3005).
#[test]
fn a_type_parameter_is_never_a_raises_type() {
    let program = "
class Failed(Exception):
    message: str


def count(n: int) -> Raises[int, Failed]:
    raise Failed(\"none\")


def made[T](build: Callable[[int], T]) -> T:
    return build(1)


def main():
    print(made(count))
    print(made(lambda i: count(i)))
";
    assert_eq!(
        check_one(program),
        "\
error: `build` has type `Callable[[i64], i64]` here, found `Callable[[i64], Raises[i64, Failed]]`
  --> main.byn:14:16
   |
14 |     print(made(count))
   |                ^^^^^ type `Callable[[i64], Raises[i64, Failed]]`
   = note: it can raise `Failed`, which this `Callable` cannot: pass a function that makes the call under `try:` and returns a value under `except Failed:`

error: `build` has type `Callable[[i64], i64]` here, found `Callable[[i64], Raises[i64, Failed]]`
  --> main.byn:15:16
   |
15 |     print(made(lambda i: count(i)))
   |                ^^^^^^^^^^^^^^^^^^ type `Callable[[i64], Raises[i64, Failed]]`
   = note: it can raise `Failed`, which this `Callable` cannot: pass a function that makes the call under `try:` and returns a value under `except Failed:`"
    );
}
