//! Variadic generics (the decision 0026 amendment, roadmap 3.19.2), through the type checker:
//! `*Ts` in a function's type parameters, unpacked at the end of a tuple or a `Callable`'s
//! parameters, and `fun(t, *args)` on a tuple. Every rejected form is tested by its full
//! rendered diagnostic.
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

/// `SciPy`'s shape: a callback with extra parameters, given by a tuple or left out, a generic
/// function passing its `args` on to another, and a tuple of known type spread into a
/// `Callable` outside any generic function.
#[test]
fn variadic_callbacks_check_clean() {
    let program = r"
def apply[*Ts](f: Callable[[f64, *Ts], f64], x: f64, args: tuple[*Ts] = ()) -> f64:
    return f(x, *args)


def twice[*Ts](f: Callable[[f64, *Ts], f64], x: f64, args: tuple[*Ts] = ()) -> f64:
    return apply(f, apply(f, x, args), args)


def call(f: Callable[[f64, f64, f64], f64], t: tuple[f64, f64]) -> f64:
    return f(1.0, *t)


def double(x: f64) -> f64:
    return 2.0 * x


def line(x: f64, slope: f64, offset: f64) -> f64:
    return slope * x + offset


def use_them() -> f64:
    return apply(double, 2.0) + twice(line, 1.0, (2.0, 0.5)) + call(line, (2.0, 0.5))
";
    assert_eq!(check_one(program), "");
}

/// Each declaration the amendment leaves out: two packs, a pack on a class, `Ts` without its
/// star, `*Ts` before another type, a star on a type parameter that is not a pack, and a
/// default other than `()`.
#[test]
fn misdeclared_packs_are_errors() {
    let program = r"
def two[*Ts, *Us](x: tuple[*Ts], y: tuple[*Us]) -> f64:
    return 0.0


def bare[*Ts](x: Ts) -> f64:
    return 0.0


def middle[*Ts](f: Callable[[*Ts, f64], f64]) -> f64:
    return 0.0


def not_pack[T](x: tuple[*T]) -> f64:
    return 0.0


def bad_default[*Ts](args: tuple[*Ts] = (1.0,)) -> f64:
    return 0.0


class Box[*Ts](Struct):
    x: f64
";
    assert_eq!(
        check_one(program),
        "\
error: a function has at most one variadic type parameter
 --> main.byn:1:14
  |
1 | def two[*Ts, *Us](x: tuple[*Ts], y: tuple[*Us]) -> f64:
  |              ^^^ a second `*Ts`
  = note: one `*Ts` takes every type left; pass the rest in one tuple

error: `Ts` stands for a list of types, not one type
 --> main.byn:5:18
  |
5 | def bare[*Ts](x: Ts) -> f64:
  |                  ^^ a variadic type parameter
  = note: unpack it at the end of a tuple or a `Callable`'s parameters: `tuple[*Ts]` or `Callable[[f64, *Ts], f64]`

error: `*Ts` comes last
 --> main.byn:9:30
  |
9 | def middle[*Ts](f: Callable[[*Ts, f64], f64]) -> f64:
  |                              ^^^ not the last type
  = note: a variadic type parameter stands for the types left at the end: `Callable[[f64, *Ts], f64]`

error: `*T` unpacks only a variadic type parameter
  --> main.byn:13:26
   |
13 | def not_pack[T](x: tuple[*T]) -> f64:
   |                          ^^ not declared `*Ts`
   = note: declare it among the type parameters, `def solve[*Ts](...)`, then write `tuple[*Ts]` or `Callable[[f64, *Ts], f64]`

error: a `tuple[*Ts]` parameter defaults only to `()`
  --> main.byn:17:41
   |
17 | def bad_default[*Ts](args: tuple[*Ts] = (1.0,)) -> f64:
   |                                         ^^^^^^ not `()`
   = note: leaving the argument out passes no extra arguments: `args: tuple[*Ts] = ()`

error: a class cannot have a variadic type parameter
  --> main.byn:21:11
   |
21 | class Box[*Ts](Struct):
   |           ^^^ `*Ts` on a class
   = note: only a function takes `*Ts`, for a callback's extra arguments"
    );
}

/// A star anywhere but on a tuple passed last to a `Callable`, `args` that do not match the
/// callback's extra parameters, and `args` left out for a callback that wants some: leaving it
/// out makes `Ts` empty.
#[test]
fn misplaced_stars_and_mismatched_args_are_errors() {
    let program = r"
def apply[*Ts](f: Callable[[f64, *Ts], f64], x: f64, args: tuple[*Ts] = ()) -> f64:
    return f(x, *args)


def line(x: f64, slope: f64) -> f64:
    return slope * x


def first(f: Callable[[f64, f64], f64], xs: list[f64], t: tuple[f64]) -> f64:
    return line(*t) + f(*xs) + f(*t, 1.0)


def use_them() -> f64:
    return apply(line, 1.0, (2.0, 3.0)) + apply(line, 1.0)
";
    assert_eq!(
        check_one(program),
        "\
error: `*` unpacking in a call is not supported here
  --> main.byn:10:17
   |
10 |     return line(*t) + f(*xs) + f(*t, 1.0)
   |                 ^^
   = note: only a tuple, as the last argument of a call to a `Callable` value, is unpacked: `fun(t, y, *args)`; pass each other argument by position or by name, such as `t[0], t[1]`

error: `*` unpacks a tuple, and `xs` is a `list[f64]`
  --> main.byn:10:26
   |
10 |     return line(*t) + f(*xs) + f(*t, 1.0)
   |                          ^^ not a tuple
   = note: pass a tuple, `args=(10.0, 28.0)`, or each argument by position

error: `*` unpacking in a call is not supported here
  --> main.byn:10:34
   |
10 |     return line(*t) + f(*xs) + f(*t, 1.0)
   |                                  ^^
   = note: only a tuple, as the last argument of a call to a `Callable` value, is unpacked: `fun(t, y, *args)`; pass each other argument by position or by name, such as `t[0], t[1]`

error: `args` has type `tuple[f64]` here, found `tuple[f64, f64]`
  --> main.byn:14:29
   |
14 |     return apply(line, 1.0, (2.0, 3.0)) + apply(line, 1.0)
   |                             ^^^^^^^^^^ type `tuple[f64, f64]`

error: `f` has type `Callable[[f64], f64]` here, found `Callable[[f64, f64], f64]`
  --> main.byn:14:49
   |
14 |     return apply(line, 1.0, (2.0, 3.0)) + apply(line, 1.0)
   |                                                 ^^^^ type `Callable[[f64, f64], f64]`"
    );
}

/// Only a left-out `tuple[*Ts]` parameter fixes its pack as empty. A left-out `k: T = T(1)`
/// fixes nothing, so `T` comes from the other arguments; it was fixed as `tuple[]`, and every
/// call reported its first argument as the wrong type (roadmap 1.9.79).
#[test]
fn a_left_out_default_of_a_type_parameter_fixes_nothing() {
    let program = r"
def scaled[T: Number](x: T, k: T = T(1)) -> T:
    return x * k


def main():
    a: f64 = scaled(2.0)
    b: int = scaled(3)
    c: f64 = scaled(2.0, 4.0)
    print(a, b, c)
";
    assert_eq!(check_one(program), "");
}

/// The program of `a_pack_of_types_moves`: each way the 0.4.0 re-scan kept, returned or passed
/// on a `tuple[*Ts]` more than once (issue #926).
const PACK_MOVES: &str = r#"
def ms(n: i64) -> str:
    s = ""
    for i in range(n):
        s += "ab"
    return s


def ident[*Ts](args: tuple[*Ts]) -> tuple[*Ts]:
    return args


def both[*Ts](args: tuple[*Ts]) -> i64:
    a = args
    b = args
    return 1


def changed[*Ts](args: InOut[tuple[*Ts]]) -> i64:
    a = args
    return 1


def owned_twice[*Ts](args: Owned[tuple[*Ts]]) -> i64:
    a = args
    b = args
    return 1


def looped[*Ts](args: Owned[tuple[*Ts]]) -> i64:
    for i in range(3):
        a = args
    return 1


def listed[*Ts](args: Owned[tuple[*Ts]]) -> i64:
    xs = [args, args]
    return len(xs)


def eat[*Ts](args: Owned[tuple[*Ts]]) -> i64:
    return 1


def eaten[*Ts](args: Owned[tuple[*Ts]]) -> i64:
    return eat(args) + eat(args)


def fixed_first[*Ts](args: tuple[f64, *Ts]) -> i64:
    a = args
    return 1


def main():
    t = (1, ms(1))
    print(ident(t), both(t))
    print(changed(t), fixed_first((1.5, ms(1))))
"#;

/// `*Ts` may stand for a `str` or a list, so a `tuple[*Ts]` moves, as an unbounded `T` does
/// (issue #926, roadmap 1.9.247). It counted as a copy type, so each form below built and freed
/// one string two or three times. No copy can be written for a pack, so the hint says so.
#[test]
fn a_pack_of_types_moves() {
    assert_eq!(
        check_one(PACK_MOVES),
        "\
error: `args` is borrowed from the caller, so it cannot be moved
 --> main.byn:9:12
  |
9 |     return args
  |            ^^^^ moved here
  = note: a call only lends its values, so the function cannot store or return one; a copy of `tuple[*Ts]` is not built, as its types are known only at each call; restructure so the value has one owner, or take it over with `args: Owned[tuple[*Ts]]`

error: `args` is borrowed from the caller, so it cannot be moved
  --> main.byn:13:9
   |
13 |     a = args
   |         ^^^^ moved here
   = note: a call only lends its values, so the function cannot store or return one; a copy of `tuple[*Ts]` is not built, as its types are known only at each call; restructure so the value has one owner, or take it over with `args: Owned[tuple[*Ts]]`

error: `args` is borrowed from the caller, so it cannot be moved
  --> main.byn:14:9
   |
14 |     b = args
   |         ^^^^ moved here
   = note: a call only lends its values, so the function cannot store or return one; a copy of `tuple[*Ts]` is not built, as its types are known only at each call; restructure so the value has one owner, or take it over with `args: Owned[tuple[*Ts]]`

error: `args` is borrowed from the caller as `InOut`, so it cannot be moved
  --> main.byn:19:9
   |
19 |     a = args
   |         ^^^^ moved here
   = note: a copy of `tuple[*Ts]` is not built, as its types are known only at each call; restructure so the value has one owner, or assign it a new value in place

error: `args` was moved
  --> main.byn:25:9
   |
25 |     b = args
   |         ^^^^ read after the move
  ::: main.byn:24:9
   |
24 |     a = args
   |         ---- `args` moved here
   = note: a value has one owner, so once it is moved `args` no longer holds it; a copy of `tuple[*Ts]` is not built, as its types are known only at each call; restructure so the value has one owner

error: `args` is moved in one pass of the loop and read in the next
  --> main.byn:31:13
   |
31 |         a = args
   |             ^^^^ moved here, inside a loop
   = note: the first pass moves the value on, so the next has none; a copy of `tuple[*Ts]` is not built, as its types are known only at each call; restructure so the value has one owner, or give `args` a new value on every path before the next pass

error: `args` was moved
  --> main.byn:36:17
   |
36 |     xs = [args, args]
   |                 ^^^^ read after the move
  ::: main.byn:36:11
   |
36 |     xs = [args, args]
   |           ---- `args` moved here
   = note: a value has one owner, so once it is moved `args` no longer holds it; a copy of `tuple[*Ts]` is not built, as its types are known only at each call; restructure so the value has one owner

error: `args` was moved
  --> main.byn:45:28
   |
45 |     return eat(args) + eat(args)
   |                            ^^^^ read after the move
  ::: main.byn:45:16
   |
45 |     return eat(args) + eat(args)
   |                ---- `args` moved here
   = note: a value has one owner, so once it is moved `args` no longer holds it; a copy of `tuple[*Ts]` is not built, as its types are known only at each call; restructure so the value has one owner

error: `args` is moved by a call in this statement and is also used in it
  --> main.byn:45:16
   |
45 |     return eat(args) + eat(args)
   |                ^^^^ `args` is used here
  ::: main.byn:45:24
   |
45 |     return eat(args) + eat(args)
   |                        --------- this call moves `args`
   = note: the rest of the statement may see `args` before or after the call; compute one of them in a statement of its own: `value = eat(args)`

error: `args` is borrowed from the caller, so it cannot be moved
  --> main.byn:49:9
   |
49 |     a = args
   |         ^^^^ moved here
   = note: a call only lends its values, so the function cannot store or return one; a copy of `tuple[f64, *Ts]` is not built, as its types are known only at each call; restructure so the value has one owner, or take it over with `args: Owned[tuple[f64, *Ts]]`"
    );
}
