//! Checking the `warnings` module (decision 0082, roadmap 1.7.23), end to end: programs that
//! misuse it go through the parser, the resolver and the checker, and the rendered diagnostics
//! are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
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

/// A correct program has no diagnostics: a category of the program's own, the built-in ones,
/// every filter call and a `catch_warnings` block.
#[test]
fn a_correct_program_checks_cleanly() {
    let program = r#"
import warnings


class SolverWarning(Warning):
    """The solver stopped early."""


def main():
    warnings.warn("plain")
    warnings.warn("slow", SolverWarning, stacklevel=1)
    warnings.simplefilter("error", RuntimeWarning, append=True)
    warnings.filterwarnings("ignore", message="old", category=FutureWarning, module="erfa")
    warnings.filterwarnings("always", lineno=12)
    warnings.simplefilter("ignore", (SolverWarning, RuntimeWarning))
    with warnings.catch_warnings():
        warnings.resetwarnings()
"#;
    assert_eq!(check_one(program), "");
}

/// A category that is not a `Warning` class, alone or in a filter's tuple, a `stacklevel` other
/// than 1 or 2, a member that is not built, the private functions `catch_warnings` uses, and
/// `is_category` with a class that is not a category or with a tuple are each reported.
#[test]
fn misuses_are_reported() {
    let program = r#"
import warnings


def main():
    warnings.warn("not a category", ValueError)
    warnings.warn("too deep", stacklevel=3)
    warnings.showwarning("shown")
    warnings.simplefilter("ignore", (RuntimeWarning, ValueError))
    depth = warnings._save()
    print(warnings.is_category("ErfaWarning", ValueError))
    print(warnings.is_category("UserWarning", (UserWarning, RuntimeWarning)))
"#;
    assert_eq!(check_one(program), MISUSES);
}

/// A warning category is a name and nothing more: a field or a method in its body is an error.
#[test]
fn a_category_has_no_fields_or_methods() {
    let program = r#"
class SolverWarning(Warning):
    """The solver stopped early."""

    steps: int
"#;
    assert_eq!(check_one(program), FIELDS);
}

/// The diagnostics of `misuses_are_reported`.
const MISUSES: &str = r#"error: `ValueError` is not a warning category
 --> main.byn:5:37
  |
5 |     warnings.warn("not a category", ValueError)
  |                                     ^^^^^^^^^^ not a category
  = note: a category is a class with the base `Warning`, such as `UserWarning` or `class ErfaWarning(Warning)` (decision 0082)

error: `stacklevel` other than 1 or 2 is not in Baryon yet
 --> main.byn:6:42
  |
6 |     warnings.warn("too deep", stacklevel=3)
  |                                          ^ not built yet
  = note: a warning names the line of its `warnings.warn` call, or with `stacklevel=2` the line that called the function (roadmap 1.7.23)

error: `warnings.showwarning` is not in Baryon yet
 --> main.byn:7:5
  |
7 |     warnings.showwarning("shown")
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
  = note: `warnings` has `warn`, `simplefilter`, `filterwarnings`, `resetwarnings`, `is_category` and `catch_warnings` (decision 0082)

error: `ValueError` is not a warning category
 --> main.byn:8:54
  |
8 |     warnings.simplefilter("ignore", (RuntimeWarning, ValueError))
  |                                                      ^^^^^^^^^^ not a category
  = note: a category is a class with the base `Warning`, such as `UserWarning` or `class ErfaWarning(Warning)` (decision 0082)

error: `warnings._save` is not in Baryon yet
 --> main.byn:9:13
  |
9 |     depth = warnings._save()
  |             ^^^^^^^^^^^^^^^^ not built yet
  = note: `warnings` has `warn`, `simplefilter`, `filterwarnings`, `resetwarnings`, `is_category` and `catch_warnings` (decision 0082)

error: `ValueError` is not a warning category
  --> main.byn:10:47
   |
10 |     print(warnings.is_category("ErfaWarning", ValueError))
   |                                               ^^^^^^^^^^ not a category
   = note: a category is a class with the base `Warning`, such as `UserWarning` or `class ErfaWarning(Warning)` (decision 0082)

error: `warnings.is_category` takes one category
  --> main.byn:11:47
   |
11 |     print(warnings.is_category("UserWarning", (UserWarning, RuntimeWarning)))
   |                                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a tuple
   = note: test each category with its own `is_category` call"#;

/// The diagnostic of `a_category_has_no_fields_or_methods`.
const FIELDS: &str = r#"error: a warning category has no fields or methods
 --> main.byn:4:5
  |
4 |     steps: int
  |     ^^^^^^^^^^ not allowed in a category
  = note: a category only names a kind of warning; the message says what happened: `warnings.warn("dubious year", ErfaWarning)` (decision 0082)"#;

/// Each call of a function, method or class marked `@deprecated` is a warning with the mark's
/// message, in either spelling; a mark without one string message is an error.
#[test]
fn deprecated_calls_are_warnings() {
    let program = r#"
import warnings
from warnings import deprecated


@deprecated("use `step` instead")
def old_step(x: float) -> float:
    return x + 1.0


@warnings.deprecated("build a `Grid` instead")
class OldGrid(Struct):
    n: int

    @deprecated("read `n`")
    def size(self) -> int:
        return self.n


@deprecated(42)
def broken():
    pass


def main():
    print(old_step(1.0))
    g = OldGrid(3)
    print(g.size())
"#;
    assert_eq!(check_one(program), DEPRECATED);
}

/// The diagnostics of `deprecated_calls_are_warnings`.
const DEPRECATED: &str = r#"warning: `old_step` is deprecated: use `step` instead
  --> main.byn:25:11
   |
25 |     print(old_step(1.0))
   |           ^^^^^^^^ deprecated
   = note: `@deprecated` marks it; `baryon build -W error` makes this an error (decision 0082)

warning: `OldGrid` is deprecated: build a `Grid` instead
  --> main.byn:26:9
   |
26 |     g = OldGrid(3)
   |         ^^^^^^^ deprecated
   = note: `@deprecated` marks it; `baryon build -W error` makes this an error (decision 0082)

warning: `size` is deprecated: read `n`
  --> main.byn:27:11
   |
27 |     print(g.size())
   |           ^^^^^^ deprecated
   = note: `@deprecated` marks it; `baryon build -W error` makes this an error (decision 0082)

error: `@deprecated` takes one message, written as a string
  --> main.byn:19:1
   |
19 | @deprecated(42)
   | ^^^^^^^^^^^^^^^ no message
   = note: the message is shown where the program is compiled, so it is written out: `@deprecated("use `step` instead")` (decision 0082)"#;

/// `stacklevel=2` where no ordinary call gives the function its caller's line is reported: in
/// a special method, a `@test` function, `main`, a `prange` loop, and a method of a class
/// that implements a trait, which a generic function can call through the trait.
#[test]
fn stacklevel_two_needs_an_ordinary_caller() {
    let program = r#"
import warnings


class Box(Struct):
    n: int

    def __init__(self, n: int):
        warnings.warn("special", stacklevel=2)
        self.n = n


class Shape(Protocol):
    def area(self) -> float: ...


class Square(Struct, Shape):
    side: float

    def area(self) -> float:
        warnings.warn("trait", stacklevel=2)
        return self.side * self.side


@test
def checks():
    warnings.warn("test", stacklevel=2)


def main():
    warnings.warn("main", stacklevel=2)
    for i in prange(4):
        warnings.warn("loop", stacklevel=2)
"#;
    assert_eq!(check_one(program), CALLERLESS);
}

/// The diagnostics of `stacklevel_two_needs_an_ordinary_caller`.
const CALLERLESS: &str = r#"error: `stacklevel=2` in a special method is not in Baryon yet
 --> main.byn:8:45
  |
8 |         warnings.warn("special", stacklevel=2)
  |                                             ^ not built yet
  = note: a function warns at its caller's line when ordinary calls reach it: a top-level function or a method of a struct (roadmap 1.7.23)

error: `stacklevel=2` in a method of a class that implements a trait is not in Baryon yet
  --> main.byn:20:43
   |
20 |         warnings.warn("trait", stacklevel=2)
   |                                           ^ not built yet
   = note: a function warns at its caller's line when ordinary calls reach it: a top-level function or a method of a struct (roadmap 1.7.23)

error: `stacklevel=2` in a `@test` function is not in Baryon yet
  --> main.byn:26:38
   |
26 |     warnings.warn("test", stacklevel=2)
   |                                      ^ not built yet
   = note: a function warns at its caller's line when ordinary calls reach it: a top-level function or a method of a struct (roadmap 1.7.23)

error: `stacklevel=2` in `main` is not in Baryon yet
  --> main.byn:30:38
   |
30 |     warnings.warn("main", stacklevel=2)
   |                                      ^ not built yet
   = note: a function warns at its caller's line when ordinary calls reach it: a top-level function or a method of a struct (roadmap 1.7.23)

error: `stacklevel=2` inside a `prange` or `simd` loop is not in Baryon yet
  --> main.byn:32:42
   |
32 |         warnings.warn("loop", stacklevel=2)
   |                                          ^ not built yet
   = note: a function warns at its caller's line when ordinary calls reach it: a top-level function or a method of a struct (roadmap 1.7.23)"#;

/// `bytest.warns` with a tuple, with a class that is not a category, with `match=` that is not
/// written out, and a `bytest` member that is not built are each reported.
#[test]
fn bytest_misuses_are_reported() {
    let program = r#"
import bytest


def main():
    start = "x"
    with bytest.warns((UserWarning, RuntimeWarning)):
        pass
    with bytest.warns(ValueError):
        pass
    with bytest.warns(UserWarning, match=start):
        pass
    bytest.raises(ValueError)
"#;
    assert_eq!(check_one(program), BYTEST);
}

/// The diagnostics of `bytest_misuses_are_reported`.
const BYTEST: &str = r"error: `bytest.warns` takes one category
 --> main.byn:6:23
  |
6 |     with bytest.warns((UserWarning, RuntimeWarning)):
  |                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ a tuple
  = note: use one `bytest.warns` block for each category

error: `ValueError` is not a warning category
 --> main.byn:8:23
  |
8 |     with bytest.warns(ValueError):
  |                       ^^^^^^^^^^ not a category
  = note: a category is a class with the base `Warning`, such as `UserWarning` or `class ErfaWarning(Warning)` (decision 0082)

error: `match=` of `bytest.warns` is written out as a string here
  --> main.byn:10:42
   |
10 |     with bytest.warns(UserWarning, match=start):
   |                                          ^^^^^ not a string written out
   = note: write the message start in quotes, or as an f-string (roadmap 1.7.25)

error: `bytest.raises` is not in Baryon yet
  --> main.byn:12:5
   |
12 |     bytest.raises(ValueError)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: `bytest` has `warns` (decision 0082)";
