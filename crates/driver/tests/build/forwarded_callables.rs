//! A function a call receives, handed on to a function value and its extra arguments (decision
//! 0095, roadmap 1.7.39), built and run: a tuple that holds a module-level function, called
//! through an index or spread into a call, and a function passed as a value that takes a
//! `Callable` itself, compiled once per function the call through the value passes. Before, the
//! LLVM backend refused both. The standard library's generic form, `residual[M]`, is tested in
//! `tests/forwarded_function_values.rs`.

use super::examples::prints;
use super::{baryon_build, package, stderr};

/// A driver that spreads its extra arguments into the callback, as the minimizers do, given two
/// different functions in turn, then a tuple's function called through an index.
const SPREAD: &str = "\
def square(x: f64) -> f64:
    return x * x


def cube(x: f64) -> f64:
    return x * x * x


def drive[*Ts](fun: Callable[[f64, *Ts], f64], args: tuple[*Ts]) -> f64:
    return fun(2.0, *args)


def residual(x: f64, scale: f64, tie: Callable[[f64], f64]) -> f64:
    return tie(x) * scale


def main():
    print(drive(residual, (3.0, square)), drive(residual, (1.0, cube)))
    t = (square, 2.0)
    print(t[0](3.0), t[1])
";

#[test]
fn a_function_in_a_tuple_is_called_directly() {
    prints("forwarded-callables-spread", SPREAD, "12.0 8.0\n9.0 2.0\n").unwrap();
}

/// A fit that hands the tie it received on to the residual function, through the extra
/// arguments, as the model fitters do: the tie changes a struct in place.
const TIE: &str = "\
class Line(Struct, Copy):
    slope: f64
    intercept: f64


def same(line: InOut[Line]) -> None:
    line.intercept = line.slope


def drive[*Ts](fun: Callable[[f64, *Ts], f64], args: tuple[*Ts]) -> f64:
    return fun(2.0, *args)


def residual(x: f64, line: Line, tied: Callable[[InOut[Line]], None]) -> f64:
    changed = Line(line.slope, line.intercept)
    tied(changed)
    return changed.slope * x + changed.intercept


def fit(line: Line, tied: Callable[[InOut[Line]], None]) -> f64:
    return drive(residual, (line, tied))


def main():
    print(fit(Line(1.5, 0.0), same))
";

#[test]
fn a_received_tie_reaches_the_residual() {
    prints("forwarded-callables-tie", TIE, "4.5\n").unwrap();
}

/// A function value that takes a `Callable`, called with the function its caller received.
const FORWARD: &str = "\
def square(x: f64) -> f64:
    return x * x


def residual(x: f64, tie: Callable[[f64], f64]) -> f64:
    return tie(x) + 1.0


def drive(fun: Callable[[f64, Callable[[f64], f64]], f64], tie: Callable[[f64], f64]) -> f64:
    return fun(2.0, tie)


def main():
    print(drive(residual, square))
";

#[test]
fn a_function_value_takes_the_function_it_is_called_with() {
    prints("forwarded-callables-forward", FORWARD, "5.0\n").unwrap();
}

/// Two `Callable` parameters of one signature, given different functions, put in one tuple: the
/// instance's types cannot say which item holds which, so the check reports it.
#[test]
fn two_received_functions_in_one_tuple_are_reported() {
    let program = "\
def square(x: f64) -> f64:
    return x * x


def cube(x: f64) -> f64:
    return x * x * x


def drive[*Ts](fun: Callable[[f64, *Ts], f64], args: tuple[*Ts]) -> f64:
    return fun(2.0, *args)


def residual(x: f64, f: Callable[[f64], f64], g: Callable[[f64], f64]) -> f64:
    return f(x) - g(x)


def both(f: Callable[[f64], f64], g: Callable[[f64], f64]) -> f64:
    return drive(residual, (f, g))


def main():
    print(both(square, cube))
";
    let directory = package("forwarded-callables-two", &[("main.byn", program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    assert!(
        stderr(&output).starts_with(
            "error: `both` cannot take `square` as its `f` and `cube` as its `g`: a tuple cannot \
             hold `f` while another parameter of its signature holds another function\n"
        ),
        "{}",
        stderr(&output)
    );
}

/// A call that leaves out a `Callable` in a function that received one of its signature (roadmap
/// 1.9.491, issue #1796).
const DEFAULT: &str = "\
def square(x: i64) -> i64:
    return x * x


def negate(x: i64) -> i64:
    return -x


def run(x: i64, f: Callable[[i64], i64] = square) -> i64:
    return f(x)


def go(g: Callable[[i64], i64]) -> None:
    print(run(3), run(3, g))


def main() -> None:
    go(negate)
";

/// The default runs, not the function the caller received.
#[test]
fn a_default_function_is_not_the_received_one() {
    prints("callables-default", DEFAULT, "9 -3\n").unwrap();
}

/// A named and a received function in tuples, unpacked, passed on and called.
const TUPLES: &str = "\
def square(x: i64) -> i64:
    return x * x


def negate(x: i64) -> i64:
    return -x


def run(x: i64, f: Callable[[i64], i64]) -> i64:
    return f(x)


def paired(g: Callable[[i64], i64]) -> i64:
    t = (square, 3)
    f, n = t
    return f(n) + run(n, t[0])


def received(g: Callable[[i64], i64]) -> i64:
    t = (g, 3)
    f, n = t
    return f(n) + run(n, t[0])


def main() -> None:
    print(paired(negate), received(negate))
";

/// Each tuple calls the function put in it.
#[test]
fn a_tuple_keeps_its_own_function() {
    prints("callables-tuples", TUPLES, "18 -6\n").unwrap();
}

/// A received function called straight from a tuple (roadmap 1.9.498, issue #1803).
const CALLED_ITEM: &str = "\
def inc(x: f64) -> f64:
    return x + 1.0


def outer(g: Callable[[f64], f64], k: f64) -> f64:
    t = (g, k)
    return t[0](t[1])


def main():
    print(outer(inc, 2.0))
";

/// The call is direct; the backend refused it before.
#[test]
fn a_received_function_is_called_from_a_tuple() {
    prints("callables-item", CALLED_ITEM, "3.0\n").unwrap();
}

/// Two locals and a received function of one signature called in a `prange`.
const IN_LOOP: &str = "\
def square(x: i64) -> i64:
    return x * x


def negate(x: i64) -> i64:
    return -x


def loop(g: Callable[[i64], i64]) -> i64:
    h = square
    k: Callable[[i64], i64] = square
    out: Array[i64, 1] = Array.zeros(4)
    for i in prange(4):
        out[i] = h(i) + k(i) + g(i)
    return out.sum()


def main() -> None:
    print(loop(negate))
";

/// The loop calls what each local holds.
#[test]
fn a_parallel_loop_calls_each_local_s_function() {
    prints("callables-loop", IN_LOOP, "22\n").unwrap();
}

/// Calls of functions taken from a tuple, a conditional and a list element whose other parts do
/// something (roadmap 1.9.495, issue #1800).
const EVALUATED: &str = "\
def square(x: f64) -> f64:
    return x * x


def take(xs: InOut[list[i64]]) -> i64:
    print(\"pop\")
    return xs.pop()


def flag() -> bool:
    print(\"flag\")
    return False


def main():
    xs = [1, 2, 3]
    print((square, take(xs))[0](3.0))
    print(len(xs))
    print((square if flag() else square)(3.0))
    f = (square, take(xs))[0]
    print(f(4.0), len(xs))
    t = (square, 2)
    print(t[0](2.0))
    pairs = [(square, 2.0)]
    print(pairs[0][0](5.0))
";

/// Each part runs; only the type was used before.
#[test]
fn an_expression_that_gives_a_function_is_computed() {
    prints(
        "callables-computed",
        EVALUATED,
        "pop\n9.0\n2\nflag\n9.0\npop\n16.0 1\n4.0\n25.0\n",
    )
    .unwrap();
}

/// A name, an argument or a tuple item that may be a named function or the one the caller
/// received (roadmap 1.9.492, issue #1797) is refused at the call, as the reference says; it
/// ran the received function before. The one a conditional expression chooses is refused there
/// (issue #1959).
#[test]
fn a_value_that_may_be_two_functions_is_reported() {
    let twice = "`h` may hold two different functions";
    let programs = [
        (
            "chosen",
            "error: both branches must be one function, found `square` and `g`",
            "\
def square(x: i64) -> i64:
    return x * x


def cube(x: i64) -> i64:
    return x * x * x


def negate(x: i64) -> i64:
    return -x


def run(x: i64, f: Callable[[i64], i64]) -> i64:
    return f(x)


def chosen(g: Callable[[i64], i64], flag: bool) -> i64:
    return run(3, square if flag else g)


def main() -> None:
    print(chosen(negate, True))
",
        ),
        (
            "rebound",
            twice,
            "\
def square(x: i64) -> i64:
    return x * x


def cube(x: i64) -> i64:
    return x * x * x


def negate(x: i64) -> i64:
    return -x


def run(x: i64, f: Callable[[i64], i64]) -> i64:
    return f(x)


def rebound(g: Callable[[i64], i64]) -> i64:
    h = g
    h = square
    return h(3)


def main() -> None:
    print(rebound(negate))
",
        ),
        (
            "tupled",
            twice,
            "\
def square(x: i64) -> i64:
    return x * x


def cube(x: i64) -> i64:
    return x * x * x


def negate(x: i64) -> i64:
    return -x


def run(x: i64, f: Callable[[i64], i64]) -> i64:
    return f(x)


def tupled(g: Callable[[i64], i64]) -> i64:
    h = g
    h = square
    t = (h, 3)
    return t[0](t[1])


def main() -> None:
    print(tupled(negate))
",
        ),
    ];
    for (name, message, program) in programs {
        let directory = package(&format!("callables-{name}"), &[("main.byn", program)]).unwrap();
        let (output, _) = baryon_build(&directory).unwrap();
        assert!(!output.status.success(), "{name} built");
        assert!(
            stderr(&output).contains(message),
            "{name}: {}",
            stderr(&output)
        );
    }
}

/// A function in a dict is refused (decision 0095): a missing key raised nothing (roadmap
/// 1.9.495, issue #1800).
#[test]
fn a_function_in_a_dict_is_reported() {
    let program = "\
def square(x: f64) -> f64:
    return x * x


def main():
    d = {\"a\": square}
    print(d[\"a\"](3.0))
";
    let directory = package("callables-dict", &[("main.byn", program)]).unwrap();
    let (output, _) = baryon_build(&directory).unwrap();
    assert!(!output.status.success());
    assert_eq!(
        stderr(&output),
        "error: a dict cannot hold a function in version 0\n \
         --> main.byn:6:9\n  |\n6 |     d = {\"a\": square}\n  |         ^^^^^^^^^^^^^ its values \
         are functions\n  = note: choose the function with `if` or `match` where it is called \
         (decision 0026)\n\n"
    );
}

/// A module-level function in a tuple that a generic struct holds, also in a struct in it, in a
/// list of structs and unpacked, is called directly, and so is a `Callable` parameter in a list's
/// tuples, by index and in loops (roadmap 1.9.1380, issue #2014), and in one taken out of a struct
/// first, as the check advises (roadmap 1.9.2077): the build stopped at most.
#[test]
fn a_function_in_a_struct_s_tuple_is_called_directly() {
    let program = "\
def twice(x: f64) -> f64:
    return x * 2.0


def half(x: f64) -> f64:
    return x / 2.0


class Box[T](Struct):
    v: T


class Outer[T](Struct):
    b: Box[T]


def received(f: Callable[[f64], f64]) -> f64:
    xs = [(f, 1), (f, 2)]
    total = xs[0][0](1.0)
    for h, n in xs:
        total += h(1.0) * n
    for t in xs:
        total += t[0](1.0)
    h, n = xs[1]
    jobs = Box(xs.copy())
    items = jobs.v
    for g, n in items:
        total += g(1.0) * n
    return total + h(1.0) + sum([h(1.0) for h, n in xs])


def main():
    b = Box((twice, 1))
    print(b.v[0](2.0), b.v[1])
    o = Outer(Box((twice, half)))
    xs = [Box((half, 3)), Box((half, 4))]
    print(o.b.v[0](2.0), o.b.v[1](2.0), xs[1].v[0](2.0), xs[1].v[1])
    f, g = o.b.v
    print(f(1.0), g(1.0))
    print(received(twice))
";
    prints(
        "struct-tuple-function",
        program,
        "4.0 1\n4.0 1.0 1.0 4\n2.0 0.5\n24.0\n",
    )
    .unwrap();
}

/// A function of `math` passed on by a function that calls itself is one instance for each
/// function, however deep the calls go (row 1.9.2288): the signature in the function's type was
/// taken for the parameter, so each step made a new type and the build never ended.
#[test]
fn a_recursive_function_passes_a_function_of_math_on() {
    let program = "\
import math


def stepped(f: Callable[[f64], f64], n: i64) -> f64:
    if n == 0:
        return f(0.0)
    return f(0.0) + stepped(math.cos, n - 1)


def swapped(f: Callable[[f64], f64], g: Callable[[f64], f64], n: i64) -> f64:
    if n == 0:
        return f(0.0)
    return swapped(g, f, n - 1)


def main():
    print(stepped(math.sin, 3))
    print(swapped(math.sin, math.cos, 2), swapped(math.sin, math.cos, 3))
";
    prints("callables-recursive-math", program, "3.0\n0.0 1.0\n").unwrap();
}
