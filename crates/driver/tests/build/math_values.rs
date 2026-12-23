//! The functions of `math` passed as values (roadmap 1.7.82), built and run: `math.cos` where a
//! `Callable[[f64], f64]` is taken. Before, naming one without a call was an error, and a
//! program wrote a function of its own around each.

use super::examples::prints;
use std::fmt::Write;
use std::io;

/// Functions of one and of two numbers, on `f64` and `f32`, that give a float, an `int` or a
/// `bool`; as an argument, a default, a local and in a generic function and a `prange` loop.
/// `cut` is `math.trunc` of a `Float` type parameter, which clang refused before.
const VALUES: &str = r"import math
from math import atan2, sin


def twice(f: Callable[[f64], f64], x: f64) -> f64:
    return f(f(x))


def single(f: Callable[[f32], f32], x: f32) -> f32:
    return f(x)


def both(f: Callable[[f64, f64], f64]) -> f64:
    return f(1.0, 2.0)


def whole(f: Callable[[f64], int]) -> int:
    return f(-2.5)


def tests(f: Callable[[f64], bool]) -> bool:
    return f(math.nan)


def wave(x: f64, f: Callable[[f64], f64] = math.cos) -> f64:
    return f(x)


def apply[T](f: Callable[[T], T], x: T) -> T:
    return f(x)


def fill(f: Callable[[f64], f64], n: int) -> Array[f64, 1]:
    out = Array.zeros(n)
    for i in prange(n):
        out[i] = f(f64(i))
    return out


def cut[F: Float](x: F) -> int:
    return math.trunc(x)


def main():
    print(twice(math.cos, 1.0) == math.cos(math.cos(1.0)), twice(sin, 1.0))
    print(single(math.exp, 1.0), both(atan2), both(math.pow), both(math.hypot))
    print(whole(math.floor), whole(math.ceil), whole(math.trunc), tests(math.isnan))
    print(wave(0.0), wave(1.0, math.tan), twice(math.log, 10.0), twice(math.degrees, 1.0))
    f = math.sqrt
    print(f(2.0), apply(math.cos, 0.5))
    print(fill(math.sin, 3))
    print(cut(2.9), cut(f32(-2.9)))
";

/// Each value makes the call it names.
#[test]
fn functions_of_math_are_values() -> io::Result<()> {
    prints(
        "math-values",
        VALUES,
        "True 0.7456241416655579\n\
         2.7182817 0.4636476090008061 1.0 2.23606797749979\n\
         -3 -2 -2 True\n\
         1.0 1.5574077246549023 0.834032445247956 3282.806350011744\n\
         1.4142135623730951 0.8775825618903728\n\
         [0.         0.84147098 0.90929743]\n\
         2 -2\n",
    )
}

/// Every function the library holds for a value gives what the call gives, to the last bit.
#[test]
fn every_function_of_math_gives_what_its_call_gives() -> io::Result<()> {
    let library = include_str!("../../library/math_functions.byn");
    let mut checks = String::new();
    let mut count = 0;
    for line in library.lines() {
        let Some((name, rest)) = line
            .strip_prefix("def ")
            .and_then(|line| line.split_once("[F: Float]"))
        else {
            continue;
        };
        let arguments = match rest.matches(": F").count() {
            1 => "0.7",
            2 => "0.7, 1.9",
            _ => "0.7, 1.9, 2.3",
        };
        count += 1;
        let _ = write!(
            checks,
            "    {name} = math.{name}\n    same += int({name}({arguments}) == math.{name}({arguments}) or \
             math.isnan(f64({name}({arguments}))))\n"
        );
    }
    let program = format!("import math\n\n\ndef main():\n    same = 0\n{checks}    print(same)\n");
    assert!(count > 30, "found {count} functions in the library file");
    prints("math-values-all", &program, &format!("{count}\n"))
}
