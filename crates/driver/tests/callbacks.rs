//! Callbacks that version 0 leaves out (decision 0026, roadmap 1.9.41), end to end through the
//! type checker: each is a checker error at the expression or annotation that names the
//! record, where before it passed the checker and failed in lowering or the backend.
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

/// A function that takes a callback, and a struct with a method, a function of the class and
/// `__call__`, shared by the tests below.
const SHARED: &str = r"
def apply(f: Callable[[f64], f64], x: f64) -> f64:
    return f(x)


class Scale(Struct, Copy):
    k: f64

    def at(self, x: f64) -> f64:
        return self.k * x

    def double(x: f64) -> f64:
        return 2.0 * x

    def __call__(self, x: f64) -> f64:
        return self.k * x


def twice[T: Float](x: T) -> T:
    return x + x
";

/// A bound method, a function of a class and a generic function read as a value are reported.
/// A struct value called through `__call__` (decision 0058), the method called by name, and a
/// module-level function passed check clean.
#[test]
fn methods_and_generic_functions_as_values_are_reported() {
    let program = format!(
        "{SHARED}{}",
        r"

def half(x: f64) -> f64:
    return x / 2.0


def main():
    s = Scale(2.0)
    print(apply(s.at, 1.0))
    print(apply(Scale.double, 1.0))
    print(apply(twice, 1.0))
    print(s(3.0))
    print(s.__call__(3.0), apply(half, 1.0), twice(1.0))
"
    );
    assert_eq!(
        check_one(&program),
        "\
error: the method `at` cannot be used as a value in version 0
  --> main.byn:28:17
   |
28 |     print(apply(s.at, 1.0))
   |                 ^^^^ a method, not called
   = note: only a module-level function can be passed as a `Callable` (decision 0026); call the method inside one, or make the type implement a trait and pass the value

error: the method `double` cannot be used as a value in version 0
  --> main.byn:29:17
   |
29 |     print(apply(Scale.double, 1.0))
   |                 ^^^^^^^^^^^^ a method, not called
   = note: only a module-level function can be passed as a `Callable` (decision 0026); call the method inside one, or make the type implement a trait and pass the value

error: the generic function `twice` cannot be used as a value in version 0
  --> main.byn:30:17
   |
30 |     print(apply(twice, 1.0))
   |                 ^^^^^ a generic function, not called
   = note: its type arguments cannot be worked out from a `Callable` yet (decision 0026); pass a function that is not generic, which may call this one"
    );
}

/// A struct with `__call__` passed to a `Callable` parameter is an error whose note names
/// decisions 0026 and 0058, and calling a struct without `__call__` is an error that says what
/// a struct needs to be called.
#[test]
fn callable_structs_are_not_function_values() {
    let program = format!(
        "{SHARED}{}",
        r"

class Plain(Struct, Copy):
    k: f64


def main():
    s = Scale(2.0)
    print(apply(s, 1.0))
    p = Plain(1.0)
    print(p(2.0))
"
    );
    assert_eq!(
        check_one(&program),
        "\
error: `f` has type `Callable[[f64], f64]`, found `Scale`
  --> main.byn:28:17
   |
28 |     print(apply(s, 1.0))
   |                 ^ type `Scale`
   = note: a struct with `__call__` can be called, but a `Callable` takes only a module-level function (decisions 0026 and 0058); pass a function that calls it

error: `p` has type `Plain`, which cannot be called
  --> main.byn:30:11
   |
30 |     print(p(2.0))
   |           ^^^^^^ not a function
   = note: a struct is called through a `__call__` method, which this one does not define"
    );
}

/// Calling the result of a call that is not a function or a struct with `__call__` is an
/// error that names the expression and its type.
#[test]
fn results_that_are_not_functions_are_not_called() {
    let program = r"
def two() -> f64:
    return 2.0


def main():
    print(two()(1.0))
";
    assert_eq!(
        check_one(program),
        "\
error: `two()` has type `f64`, which cannot be called
 --> main.byn:6:11
  |
6 |     print(two()(1.0))
  |           ^^^^^^^^^^ not a function"
    );
}

/// A `Callable` in a struct field, inside a parameter's type, and as a return type.
#[test]
fn stored_callables_are_reported() {
    let program = r"
class Problem(Struct):
    f: Callable[[f64], f64]


def newton(f: Callable[[f64], f64], jac: Callable[[f64], f64] | None = None) -> f64:
    return f(1.0)


def many(fs: list[Callable[[f64], f64]]) -> f64:
    return 0.0


def pick(x: f64) -> Callable[[f64], f64]:
    return pick
";
    assert_eq!(
        check_one(program),
        "\
error: a struct field cannot hold a `Callable` in version 0
 --> main.byn:2:8
  |
2 |     f: Callable[[f64], f64]
  |        ^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
  = note: a `Callable` is a parameter type only (decision 0026); pass the function to each function that calls it, or give the struct a method

error: a parameter of type `Callable[[f64], f64] | None` is not supported in version 0
 --> main.byn:5:42
  |
5 | def newton(f: Callable[[f64], f64], jac: Callable[[f64], f64] | None = None) -> f64:
  |                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
  = note: a `Callable` must be a parameter's whole type, not optional or inside another type (decision 0026); write a second function for the case without it

error: a parameter of type `list[Callable[[f64], f64]]` is not supported in version 0
 --> main.byn:9:14
  |
9 | def many(fs: list[Callable[[f64], f64]]) -> f64:
  |              ^^^^^^^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
  = note: a `Callable` must be a parameter's whole type, not optional or inside another type (decision 0026); write a second function for the case without it

error: a function cannot return a `Callable` in version 0
  --> main.byn:13:21
   |
13 | def pick(x: f64) -> Callable[[f64], f64]:
   |                     ^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
   = note: a `Callable` is a parameter type only (decision 0026); return the value the function computes, or pass the function on as an argument"
    );
}

/// A variable that holds one function given another of the same signature names both, since
/// their `Callable` types print alike, and says why one variable holds one function (roadmap
/// 1.9.157, issue #826).
#[test]
fn a_variable_given_a_second_function_names_both() {
    let program = r"
def double(x: f64) -> f64:
    return 2.0 * x


def square(x: f64) -> f64:
    return x * x


def main():
    f = double
    f = square
    print(f(3.0))
";
    assert_eq!(
        check_one(program),
        "\
error: `f` holds the function `double`, so it cannot hold the function `square`
  --> main.byn:11:9
   |
11 |     f = square
   |         ^^^^^^ another function
   = note: each function is a value of its own type, compiled into the code that calls it (decision 0026), so one variable holds one function; choose between them where you call them, or give each its own name"
    );
}

/// A list, a conditional expression and a pack argument that would hold two different
/// functions, or a function inside a tuple where a `Callable` is expected, name the function in
/// a note, since their types print alike (issue #929).
#[test]
fn mismatched_functions_are_named() {
    let program = r"
def sq(x: f64) -> f64:
    return x * x


def cube(x: f64) -> f64:
    return x * x * x


def apply[*Ts](f: Callable[[f64, *Ts], f64], x: f64, args: tuple[*Ts]) -> f64:
    return f(x, *args)


def g2(x: f64, h: Callable[[f64], f64]) -> f64:
    return h(x)


def pick(c: bool) -> f64:
    fs = [sq, cube]
    g = sq if c else cube
    return apply(g2, 2.0, (sq,)) + g(1.0) + fs[0](1.0)


def main():
    print(pick(True))
";
    assert_eq!(check_one(program), FUNCTION_NOTES);
}

/// What [`mismatched_functions_are_named`] reports.
const FUNCTION_NOTES: &str = "error: list items must share one type, found `Callable[[f64], f64]` and `Callable[[f64], f64]`
  --> main.byn:18:15
   |
18 |     fs = [sq, cube]
   |               ^^^^ a different type
   = note: `sq` and `cube` are different functions, and which function a value holds must be known when compiling (decision 0026)

error: both branches must have one type, found `Callable[[f64], f64]` and `Callable[[f64], f64]`
  --> main.byn:19:9
   |
19 |     g = sq if c else cube
   |         ^^^^^^^^^^^^^^^^^ branches differ
   = note: `sq` and `cube` are different functions, and which function a value holds must be known when compiling (decision 0026)

error: `args` has type `tuple[Callable[[f64], f64]]` here, found `tuple[Callable[[f64], f64]]`
  --> main.byn:20:27
   |
20 |     return apply(g2, 2.0, (sq,)) + g(1.0) + fs[0](1.0)
   |                           ^^^^^ type `tuple[Callable[[f64], f64]]`
   = note: `sq` is a function, which matches a `Callable` only as a parameter's whole type, not inside another type (decision 0026)";

/// The bug hunt's program for issue #827, with the modes each function really has.
const HUNT: &str = r#"
def mk(n: i64) -> list[i64]:
    return [i for i in range(n)]


def ms(n: i64) -> str:
    s = ""
    for i in range(n):
        s += "ab"
    return s


def g(a: InOut[list[i64]], b: list[i64]) -> i64:
    a.append(b[0])
    return len(a)


def eat(s: Owned[str]) -> i64:
    return len(s)


def grow(a: InOut[list[i64]]) -> i64:
    a.append(7)
    return len(a)


def use(f: Callable[[list[i64]], i64], xs: list[i64]) -> i64:
    return f(xs)


def twice(f: Callable[[Owned[str]], i64], s: Owned[str]) -> i64:
    return f(s) + f(s)


def main():
    xs = mk(5)
    f = g
    print(f(xs, xs))
    s = ms(3)
    h = eat
    print(h(s))
    print(s)
    ys = mk(5)
    print(use(grow, ys))
    zs = mk(5)
    k = grow
    zs[0] = k(zs)
    print(twice(eat, ms(2)))
    for x in zs:
        print(x, k(zs))
"#;

/// A function's modes are part of its `Callable` type (decision 0077), so each form of the bug
/// hunt's program (issue #827) is now an error: a function passed where its modes do not
/// match, and calls through a value that move, change or loop as a direct call may not.
#[test]
fn a_call_through_a_callable_is_checked_by_mode() {
    let program = HUNT;
    assert_eq!(
        check_one(program),
        "\
error: `s` was moved
  --> main.byn:31:21
   |
31 |     return f(s) + f(s)
   |                     ^ read after the move
  ::: main.byn:31:14
   |
31 |     return f(s) + f(s)
   |              - `s` moved here
   = note: to keep both, move a copy: `s.copy()`

error: `s` is moved by a call in this statement and is also used in it
  --> main.byn:31:14
   |
31 |     return f(s) + f(s)
   |              ^ `s` is used here
  ::: main.byn:31:19
   |
31 |     return f(s) + f(s)
   |                   ---- this call moves `s`
   = note: the rest of the statement may see `s` before or after the call; compute one of them in a statement of its own: `value = f(s)`

error: `xs` is changed by this call and also passed to it
  --> main.byn:37:17
   |
37 |     print(f(xs, xs))
   |                 ^^ `xs` again
  ::: main.byn:37:13
   |
37 |     print(f(xs, xs))
   |             -- `xs` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `xs.copy()`

error: `s` was moved
  --> main.byn:41:11
   |
41 |     print(s)
   |           ^ read after the move
  ::: main.byn:40:13
   |
40 |     print(h(s))
   |             - `s` moved here
   = note: to keep both, move a copy: `s.copy()`

error: `f` has type `Callable[[list[i64]], i64]`, found `Callable[[InOut[list[i64]]], i64]`
  --> main.byn:43:15
   |
43 |     print(use(grow, ys))
   |               ^^^^ type `Callable[[InOut[list[i64]]], i64]`

error: `zs` is changed by a call in this statement and is also used in it
  --> main.byn:46:5
   |
46 |     zs[0] = k(zs)
   |     ^^^^^ `zs[0]` is used here
  ::: main.byn:46:13
   |
46 |     zs[0] = k(zs)
   |             ----- this call changes `zs`
   = note: the rest of the statement may see `zs` before or after the call; compute one of them in a statement of its own: `value = k(zs)`

error: `zs` cannot be changed while a loop goes over it
  --> main.byn:49:20
   |
49 |         print(x, k(zs))
   |                    ^^ changed here
  ::: main.byn:48:14
   |
48 |     for x in zs:
   |              -- the loop goes over `zs` here
   = note: loop over the indices instead: `for i in range(len(zs)):`"
    );
}

/// A wrapper inside a `Callable` takes one type, as it does in a `def`, and a tuple spread
/// into an `Owned` or `InOut` parameter is not built yet; the same `Callable` called by
/// position checks clean.
#[test]
fn modes_in_a_callable_are_written_as_a_def_writes_them() {
    let program = r#"
def eat(x: f64, s: Owned[str]) -> f64:
    return x


def spread(f: Callable[[f64, Owned[str]], f64], t: tuple[str]) -> f64:
    return f(1.0, *t)


def wrong(f: Callable[[InOut[f64, i64]], f64]) -> f64:
    return 0.0


def fine(f: Callable[[f64, Owned[str]], f64], s: Owned[str]) -> f64:
    return f(2.0, s)


def main():
    print(fine(eat, "a"))
"#;
    assert_eq!(
        check_one(program),
        "\
error: `*t` fills argument 2, which is `Owned`, and a tuple's element passed that way is not built yet
 --> main.byn:6:19
  |
6 |     return f(1.0, *t)
  |                   ^^ not built yet
  = note: pass that argument by position, before the `*`

error: `InOut` takes 1 type argument, found 2
 --> main.byn:9:24
  |
9 | def wrong(f: Callable[[InOut[f64, i64]], f64]) -> f64:
  |                        ^^^^^^^^^^^^^^^ wrong number of arguments
  = note: for example `InOut[Array[f64, 1]]`"
    );
}
