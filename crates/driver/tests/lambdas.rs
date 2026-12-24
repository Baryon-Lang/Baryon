//! The errors of a `lambda`, which is written as the argument of a call and only reads the
//! variables around it (the decision 0026 amendment of 2026-12-23, roadmap 1.7.95). The programs
//! that build are in `tests/build/lambdas.rs`.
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

/// The functions the programs give a lambda to, or call in one.
const FUNCTIONS: &str = "\
def each(xs: list[int], f: Callable[[int], int]) -> list[int]:
    return [f(x) for x in xs]


def bump(n: InOut[int]) -> int:
    n += 1
    return n


def eat(xs: Owned[list[int]]) -> int:
    return len(xs)


def both(xs: InOut[list[int]], f: Callable[[int], int]) -> None:
    xs.append(f(0))


def anything[T](x: T) -> None:
    pass

";

/// Nothing keeps a lambda past the call it is an argument of: not a variable, a list, a
/// `return` or a call of the lambda itself.
#[test]
fn a_lambda_that_would_be_kept_is_an_error() {
    let program = r"
def made() -> Callable[[int], int]:
    return lambda x: x


def main():
    f = lambda x: x
    print([lambda x: x])
    print((lambda x: x)(3))
";
    assert_eq!(check_one(program), KEPT);
}

/// What [`a_lambda_that_would_be_kept_is_an_error`] reports.
const KEPT: &str = r"error: a `lambda` is written as an argument of a call
 --> main.byn:2:12
  |
2 |     return lambda x: x
  |            ^^^^^^^^^^^
  = note: `sorted(words, key=lambda word: len(word))` runs it and lets go of it; a function to keep, store or return is defined with `def` at the top level of the module

error: a `lambda` is written as an argument of a call
 --> main.byn:6:9
  |
6 |     f = lambda x: x
  |         ^^^^^^^^^^^
  = note: `sorted(words, key=lambda word: len(word))` runs it and lets go of it; a function to keep, store or return is defined with `def` at the top level of the module

error: a `lambda` is written as an argument of a call
 --> main.byn:7:12
  |
7 |     print([lambda x: x])
  |            ^^^^^^^^^^^
  = note: `sorted(words, key=lambda word: len(word))` runs it and lets go of it; a function to keep, store or return is defined with `def` at the top level of the module

error: a `lambda` is written as an argument of a call
 --> main.byn:8:12
  |
8 |     print((lambda x: x)(3))
  |            ^^^^^^^^^^^
  = note: `sorted(words, key=lambda word: len(word))` runs it and lets go of it; a function to keep, store or return is defined with `def` at the top level of the module

error: a function cannot return a `Callable` in version 0
 --> main.byn:1:15
  |
1 | def made() -> Callable[[int], int]:
  |               ^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
  = note: a `Callable` is a parameter type only (decision 0026); return the value the function computes, or pass the function on as an argument";

/// A lambda takes as many plain values as the call passes it and gives the type it wants, and its
/// types come from there, so a call that says nothing about them is an error.
#[test]
fn a_lambda_takes_and_gives_what_the_call_wants() {
    let program = r#"
def main():
    xs = [1, 2]
    print(each(xs, lambda x, y: x))
    print(each(xs, lambda x=1: x))
    print(each(xs, lambda x: 1.5))
    print(each(xs, lambda x: missing))
    print(sorted(xs, key=lambda x: None))
    print(sorted(["a"], key=lambda word: word))
    anything(lambda x: x)
"#;
    assert_eq!(check_one(&format!("{FUNCTIONS}{program}")), SIGNATURES);
}

/// What [`a_lambda_takes_and_gives_what_the_call_wants`] reports.
const SIGNATURES: &str = r#"error: undefined name `missing`
  --> main.byn:27:30
   |
27 |     print(each(xs, lambda x: missing))
   |                              ^^^^^^^ not defined in this scope

error: this `lambda` takes 2 values, but is called with 1 value
  --> main.byn:24:20
   |
24 |     print(each(xs, lambda x, y: x))
   |                    ^^^^^^^^^^^^^^ another number of values
   = note: it is called with `(i64)`

error: a `lambda` takes plain parameters, without a default, `*` or `/`
  --> main.byn:25:27
   |
25 |     print(each(xs, lambda x=1: x))
   |                           ^^^ not a plain parameter
   = note: a lambda reads the variables around it, so `lambda x: x * k` needs no `k=k`; for anything else define a function with `def`

error: expected `i64`, found `f64`
  --> main.byn:26:30
   |
26 |     print(each(xs, lambda x: 1.5))
   |                              ^^^ the `lambda` must give `i64`
   = note: say how it becomes whole: `int(1.5)` drops the fraction, `round(1.5)` rounds

error: `key=` of `sorted` gives `None`, which cannot be sorted by
  --> main.byn:28:26
   |
28 |     print(sorted(xs, key=lambda x: None))
   |                          ^^^^^^^^^^^^^^ no order to sort by
   = note: give a number, a `bool`, a `str`, or a tuple of those

error: `word` is borrowed from the caller, so it cannot be moved
  --> main.byn:29:42
   |
29 |     print(sorted(["a"], key=lambda word: word))
   |                                          ^^^^ moved here
   = note: move a copy instead: `print(sorted(["a"], key=lambda word: word.copy()))`

error: the types of this `lambda`'s parameters are not known here
  --> main.byn:30:14
   |
30 |     anything(lambda x: x)
   |              ^^^^^^^^^^^ nothing here says what it takes
   = note: a lambda takes its parameters' types from the call it is given to; pass it where a `Callable[...]` of known types is wanted, or define a function with `def`"#;

/// A lambda neither changes nor moves what it reads, and the call it is given to does not change
/// it either while the lambda reads it.
#[test]
fn a_lambda_only_reads_the_variables_around_it() {
    let program = r"
def main():
    xs = [1, 2]
    n = 3
    print(each(xs, lambda x: bump(n)))
    print(each(xs, lambda x: eat(xs)))
    both(xs, lambda x: xs[x])
    xs.sort(key=lambda x: xs[x - 1])
    print(each([bump(n)], lambda x: n))
";
    assert_eq!(check_one(&format!("{FUNCTIONS}{program}")), CHANGES);
}

/// What [`a_lambda_only_reads_the_variables_around_it`] reports.
const CHANGES: &str = r"error: a `lambda` only reads the variables around it, so `n` cannot be changed
  --> main.byn:25:35
   |
25 |     print(each(xs, lambda x: bump(n)))
   |                                   ^ changed here
   = note: do it in the function around the `lambda`, before or after the call

error: a `lambda` only reads the variables around it, so `xs` cannot be moved
  --> main.byn:26:34
   |
26 |     print(each(xs, lambda x: eat(xs)))
   |                                  ^^ moved here
   = note: give a copy instead: `print(each(xs, lambda x: eat(xs.copy())))`

error: `xs` is changed by this call and also passed to it
  --> main.byn:27:24
   |
27 |     both(xs, lambda x: xs[x])
   |                        ^^ `xs` again
  ::: main.byn:27:10
   |
27 |     both(xs, lambda x: xs[x])
   |          -- `xs` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `xs.copy()`

error: `xs` is changed by this call and also passed to it
  --> main.byn:28:27
   |
28 |     xs.sort(key=lambda x: xs[x - 1])
   |                           ^^ `xs` again
  ::: main.byn:28:5
   |
28 |     xs.sort(key=lambda x: xs[x - 1])
   |     -- `xs` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `xs.copy()`

error: `n` is changed by a call in this statement and is also used in it
  --> main.byn:29:37
   |
29 |     print(each([bump(n)], lambda x: n))
   |                                     ^ `n` is used here
  ::: main.byn:29:17
   |
29 |     print(each([bump(n)], lambda x: n))
   |                 ------- this call changes `n`
   = note: the rest of the statement may see `n` before or after the call; compute one of them in a statement of its own: `value = bump(n)`";

/// The places a lambda is not built in yet each say so.
#[test]
fn a_lambda_not_built_yet_says_what_to_write() {
    let program = r"
class Late(Struct):
    first: int

    def __init__(self, xs: list[int]) -> None:
        self.first = xs[0]
        print(each(xs, lambda x: x + self.first))


def held(xs: list[int], f: Callable[[int], int]) -> list[int]:
    return each(xs, lambda x: -f(x))


def main():
    for i in prange(2):
        print(each([1], lambda x: x + i))
";
    assert_eq!(check_one(&format!("{FUNCTIONS}{program}")), NOT_BUILT);
}

/// What [`a_lambda_not_built_yet_says_what_to_write`] reports.
const NOT_BUILT: &str = r"error: a `lambda` that reads the struct `__init__` is building is not built yet
  --> main.byn:27:38
   |
27 |         print(each(xs, lambda x: x + self.first))
   |                                      ^^^^ not built yet
   = note: define a function with `def` at the top level of the module instead

error: a `lambda` that reads `f`, which holds a function, is not built yet
  --> main.byn:31:32
   |
31 |     return each(xs, lambda x: -f(x))
   |                                ^ not built yet
   = note: define a function with `def` at the top level of the module instead

error: a `lambda` that is inside a `prange` or `simd` loop is not built yet
  --> main.byn:36:25
   |
36 |         print(each([1], lambda x: x + i))
   |                         ^^^^^^^^^^^^^^^ not built yet
   = note: define a function with `def` at the top level of the module instead";

/// A lambda whose result no overload returns exactly leaves the call ambiguous, with both listed.
#[test]
fn a_lambda_that_gives_neither_type_leaves_the_call_ambiguous() {
    let program = r"
class Pixels(Struct):
    values: list[int]

    def point(self, change: Callable[[int], int]) -> int:
        return change(self.values[0])

    def point(self, change: Callable[[int], f64]) -> f64:
        return change(self.values[0])


def main():
    print(Pixels([1]).point(lambda v: v > 0))
";
    assert_eq!(check_one(program), NEITHER);
}

/// What [`a_lambda_that_gives_neither_type_leaves_the_call_ambiguous`] reports.
const NEITHER: &str = r"error: this call of `point` fits more than one overload
  --> main.byn:12:11
   |
12 |     print(Pixels([1]).point(lambda v: v > 0))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ ambiguous call
   = note: the overloads are `def point(self, change: Callable[[int], int]) -> int`, `def point(self, change: Callable[[int], f64]) -> f64`";
