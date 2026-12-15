//! Errors, end to end: `Raises`, `raise`, `try` and `except`, through every stage up to the
//! type checker, and the most error types a function may raise.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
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

/// Declared errors pass on through calls, a `try` handles one error and passes on another, an
/// `except` binds the error, a tuple `except` catches two, and a bare `raise` re-raises.
#[test]
fn handled_errors_check_clean() {
    let program = r"
class ConvergenceError(Exception):
    iterations: i64
    residual: f64


class ShapeError(Exception):
    expected: i64


def solve(n: i64) -> Raises[f64, ConvergenceError | ShapeError]:
    if n < 0:
        raise ShapeError(0)
    if n > 1000:
        raise ConvergenceError(n, 0.5)
    return 1.0


def passes_on(n: i64) -> Raises[f64, ConvergenceError | ShapeError]:
    return solve(n) * 2.0


def handles_one(n: i64) -> Raises[f64, ShapeError]:
    try:
        return solve(n)
    except ConvergenceError as error:
        return error.residual


def handles_all(n: i64) -> f64:
    try:
        x = solve(n)
    except (ConvergenceError, ShapeError):
        x = 0.0
    return x


def again(n: i64) -> Raises[f64, ConvergenceError | ShapeError]:
    try:
        return solve(n)
    except ConvergenceError:
        raise
";
    assert_eq!(check_one(program), "");
}

/// An error neither caught nor declared, from a call and from a `raise`, raising a value that
/// is not an error, catching a type that is not an error, and a bare `raise` outside `except`.
#[test]
fn unhandled_errors_are_reported() {
    let program = r"
class ConvergenceError(Exception):
    iterations: i64


class ShapeError(Exception):
    expected: i64


def solve(n: i64) -> Raises[f64, ConvergenceError | ShapeError]:
    return 1.0


def careless(n: i64) -> Raises[f64, ShapeError]:
    try:
        x = solve(n)
    except f64:
        x = 0.0
    if x < 0.0:
        raise ConvergenceError(n)
    return x


def main():
    raise 3
    raise
";
    assert_eq!(
        check_one(program),
        "\
error: `f64` is not an error type
  --> main.byn:16:12
   |
16 |     except f64:
   |            ^^^ expected an error type
   = note: an error type is a class with the base `Exception`

error: `solve` can fail with `ConvergenceError`, which is not handled here
  --> main.byn:15:13
   |
15 |         x = solve(n)
   |             ^^^^^^^^ can fail with `ConvergenceError`
   = note: catch it with `try:` and `except ConvergenceError:`, or let it pass on by declaring `-> Raises[f64, ShapeError | ConvergenceError]`

error: this `raise` fails with `ConvergenceError`, which is not handled here
  --> main.byn:19:15
   |
19 |         raise ConvergenceError(n)
   |               ^^^^^^^^^^^^^^^^^^^ can fail with `ConvergenceError`
   = note: catch it with `try:` and `except ConvergenceError:`, or let it pass on by declaring `-> Raises[f64, ShapeError | ConvergenceError]`

error: `raise` needs an error, found `i64`
  --> main.byn:24:11
   |
24 |     raise 3
   |           ^ not an error type
   = note: an error type is a class with the base `Exception`

error: a bare `raise` must be inside an `except` block
  --> main.byn:25:5
   |
25 |     raise
   |     ^^^^^ nothing to raise again
   = note: raise an error value: `raise SolverError(...)`"
    );
}

/// The name an `except ... as` binds belongs to its clause, as Python deletes it when the
/// clause ends (roadmap 1.9.32): each clause may give `error` its own type, and a read after the
/// `try` finds no `error`.
#[test]
fn except_names_belong_to_their_clause() {
    let program = r#"
class Negative(Exception):
    value: f64


def parse(text: str) -> Raises[f64, ValueError | Negative]:
    return float(text)


def main():
    try:
        print(parse("1"))
    except Negative as error:
        print(error.value)
    except ValueError as error:
        print(error.message)
    print(error)
"#;
    assert_eq!(
        check_one(program),
        "\
error: undefined name `error`
  --> main.byn:16:11
   |
16 |     print(error)
   |           ^^^^^ not defined in this scope"
    );
}

/// An `except` naming two error types binds a variable lowering gives no type yet, so reading
/// it is a checker error rather than a stop in the backend (roadmap 1.9.154, issue #823); a
/// clause that does not read it, and a bare `raise`, still check.
#[test]
fn reading_an_error_caught_as_one_of_several_types_is_reported() {
    let program = r#"
class Negative(Exception):
    value: f64


def parse(text: str) -> Raises[f64, ValueError | Negative]:
    return float(text)


def again() -> Raises[f64, ValueError | Negative]:
    try:
        return parse("1")
    except (ValueError, Negative) as error:
        raise


def main():
    try:
        print(parse("1"))
    except (ValueError, Negative) as error:
        print(error)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `error` may hold one of several error types, which is not built yet
  --> main.byn:20:15
   |
20 |         print(error)
   |               ^^^^^ caught by an `except` naming several types
   = note: catch each error type in its own `except` clause to use the error, or drop `as error`"
    );
}

/// `int(text)` and `float(text)` raise the library's `ValueError` (decision 0037), so a
/// function that neither catches it nor lists it is told to; another number type cannot read
/// text, and a number converts as before, without `Raises`.
#[test]
fn reading_a_number_from_text_can_fail_with_value_error() {
    let program = r"
def parse(text: str) -> i64:
    return int(text)


def scale(text: str) -> f32:
    return f32(text)


def ok(x: f64) -> i64:
    return int(x)
";
    assert_eq!(
        check_one(program),
        "\
error: `int` can fail with `ValueError`, which is not handled here
 --> main.byn:2:12
  |
2 |     return int(text)
  |            ^^^^^^^^^ can fail with `ValueError`
  = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[i64, ValueError]`

error: `f32(...)` cannot read a number from a `str`
 --> main.byn:6:12
  |
6 |     return f32(text)
  |            ^^^^^^^^^ not `int` or `float`
  = note: read it with `int(text)` or `float(text)`, then convert the number"
    );
}

/// A bare `raise` after the handler moved its error, or a field of it, all of it or under an
/// `if`, is the error `raise e` gets (roadmap 1.9.147): before, it raised the moved error,
/// and the caller's handler read freed memory. A bare `raise` after only reading the error
/// checks clean.
#[test]
fn a_bare_raise_after_a_move_is_reported() {
    let program = r#"
class E(Exception):
    msg: str


def mk(n: i64) -> str:
    s = ""
    for i in range(n):
        s += "ab"
    return s


def eat(s: Owned[str]):
    pass


def fail() -> Raises[str, E]:
    raise E(mk(3))


def mid(c: bool) -> Raises[str, E]:
    try:
        return fail()
    except E as e:
        m = e.msg
        raise


def whole() -> Raises[str, E]:
    try:
        return fail()
    except E as e:
        g = e
        raise


def maybe(c: bool) -> Raises[str, E]:
    try:
        return fail()
    except E as e:
        if c:
            eat(e.msg)
        raise


def fine() -> Raises[str, E]:
    try:
        return fail()
    except E as e:
        print(e.msg)
        raise


def main():
    try:
        print(fine())
    except E as e:
        print("caught", e.msg)
"#;
    assert_eq!(check_one(program), RAISED_AFTER_MOVE);
}

/// What [`a_bare_raise_after_a_move_is_reported`] reports.
const RAISED_AFTER_MOVE: &str = "\
error: `e` was moved
  --> main.byn:25:9
   |
25 |         raise
   |         ^^^^^ `raise` raises `e` again after the move
  ::: main.byn:24:13
   |
24 |         m = e.msg
   |             ----- `e` moved here
   = note: a bare `raise` raises the error `e` holds; to keep both, move a copy: `e.msg.copy()`

error: `e` was moved
  --> main.byn:33:9
   |
33 |         raise
   |         ^^^^^ `raise` raises `e` again after the move
  ::: main.byn:32:13
   |
32 |         g = e
   |             - `e` moved here
   = note: a bare `raise` raises the error `e` holds; a copy of `E` is not built yet, as `.copy()` on a struct is not; restructure so the value has one owner

error: `e` was moved
  --> main.byn:42:9
   |
42 |         raise
   |         ^^^^^ `raise` raises `e` again after the move
  ::: main.byn:41:17
   |
41 |             eat(e.msg)
   |                 ----- `e` moved here
   = note: a bare `raise` raises the error `e` holds; to keep both, move a copy: `e.msg.copy()`";

/// A bare `raise` after the `except` block assigns its name a new value is an error (card
/// 107): Python raises the error caught, and the block no longer holds it. `raise e` after
/// the assignment, and a new value under another name, check clean.
#[test]
fn a_bare_raise_after_the_name_is_assigned_is_reported() {
    let program = r#"
class E(Exception):
    msg: str


def fail() -> Raises[str, E]:
    raise E("x")


def again(c: bool) -> Raises[str, E]:
    try:
        return fail()
    except E as e:
        if c:
            e = E("new")
        raise


def explicit() -> Raises[str, E]:
    try:
        return fail()
    except E as e:
        e = E("new")
        raise e


def other() -> Raises[str, E]:
    try:
        return fail()
    except E as e:
        f = E("new")
        print(f.msg)
        raise


def main():
    try:
        print(explicit())
    except E as e:
        print("caught", e.msg)
"#;
    assert_eq!(check_one(program), RAISED_AFTER_ASSIGNMENT);
}

/// What [`a_bare_raise_after_the_name_is_assigned_is_reported`] reports.
const RAISED_AFTER_ASSIGNMENT: &str = r#"error: `e` is assigned a new value before this bare `raise`
  --> main.byn:15:9
   |
15 |         raise
   |         ^^^^^ Python would raise the error caught, not the new value
  ::: main.byn:14:13
   |
14 |             e = E("new")
   |             - `e` is assigned a new value here
   = note: write `raise e` to raise the new value, or give the new value another name"#;

/// A function raises at most 256 error types (roadmap 1.9.1091, Neon's issue #1500): an
/// error's tag is one byte, so the 257th type was taken for the first, and a handler for it
/// read the other error's numbers as a `str`. 256 types still check clean.
#[test]
fn more_than_256_error_types_are_reported() {
    let mut program = String::new();
    for index in 0..257 {
        program.push_str(&format!("class E{index}(Exception):\n    pass\n\n\n"));
    }
    let names = |count: usize| {
        (0..count)
            .map(|index| format!("E{index}"))
            .collect::<Vec<_>>()
            .join(" | ")
    };
    program.push_str(&format!(
        "def many() -> Raises[None, {}]:\n    raise E256()\n\n\n",
        names(257)
    ));
    program.push_str(&format!(
        "def enough() -> Raises[None, {}]:\n    raise E255()\n",
        names(256)
    ));
    let report = check_one(&program);
    assert_eq!(report.matches("error:").count(), 1, "{report}");
    assert!(
        report.starts_with(
            "error: a function raises at most 256 error types, and this one raises 257\n"
        ),
        "{report}"
    );
    assert!(
        report.ends_with(
            "too many error types\n     = note: join related errors into one error type with a \
             field that tells them apart"
        ),
        "{report}"
    );
}
