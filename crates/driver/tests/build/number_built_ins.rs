//! `divmod`, `pow` and `math.isclose` in programs built and run (roadmap 1.7.72 and 1.7.73).
//! Every expected output is what CPython 3.13 prints for the same calls.

use super::examples::prints;
use super::{BARYON, build_runtime, package, panic_report};
use std::process::Command;

/// `divmod(a, b)` is `(a // b, a % b)` with both rounded toward the divisor's sign, for every
/// number type, and may write over its own operands.
#[test]
fn divmod_gives_what_the_operators_give() {
    let program = "\
from math import inf, nan


def main():
    print(divmod(7, 2), divmod(-7, 2), divmod(7, -2), divmod(-7, -2))
    print(divmod(7.5, 2), divmod(-7.5, 2.0), divmod(1.0, 0.1), divmod(7, 2.5))
    print(divmod(5.0, inf), divmod(-0.0, 3.0), divmod(nan, 1.0))
    hours, minutes = divmod(135, 60)
    print(hours, minutes)
    pair = (17, 5)
    pair = divmod(pair[1], pair[0])
    print(pair, divmod(9, 4))
    small = divmod(u8(200), u8(7))
    print(small[0] + u8(1), small[1], divmod(i32(-9), i32(4)), divmod(f32(0.75), f32(0.5)))
    for value in [divmod(n, 3) for n in range(3)]:
        print(value, end=\" \")
    print()
";
    prints(
        "built-ins-divmod",
        program,
        "(3, 1) (-4, 1) (-4, -1) (3, -1)\n\
         (3.0, 1.5) (-4.0, 0.5) (9.0, 0.09999999999999995) (2.0, 2.0)\n\
         (0.0, 5.0) (-0.0, 0.0) (nan, nan)\n\
         2 15\n\
         (0, 5) (2, 1)\n\
         29 4 (-3, 3) (1.0, 0.25)\n\
         (0, 0) (0, 1) (0, 2) \n",
    )
    .unwrap();
}

/// `pow(a, b)` is `a ** b`, by position and by Python's names, in a generic function too.
#[test]
fn pow_of_two_numbers_is_the_operator() {
    let program = "\
def cube[T: Float](x: T) -> T:
    return pow(x, 3.0)


def main():
    print(pow(2, 10), pow(2.0, 0.5), pow(3, 2.0), pow(2, -1.0), pow(0, 0))
    print(pow(1j, 2), cube(2.0), cube(f32(1.5)), pow(exp=3, base=2), pow(-2, 3))
    x = 1.1
    y = 2.0
    print(pow(x, 2) == x**2, pow(x, y) == x**y, pow(x, 0.5) == x**0.5)
";
    prints(
        "built-ins-pow",
        program,
        "1024 1.4142135623730951 9.0 0.5 1\n\
         (-1+0j) 8.0 3.375 8 -8\n\
         True True True\n",
    )
    .unwrap();
}

/// `pow(a, b, m)` is exact where `a ** b` would pass an `int`'s range, for moduli on both sides
/// of the one the plain loop handles, negative ones, inverses and the ends of the range.
#[test]
fn pow_with_a_modulus_is_exact() {
    let program = "\
def main():
    print(pow(3, 200, 1000007), pow(-3, 5, 7), pow(3, 5, -7), pow(5, 0, 1), pow(6, 2, 4))
    print(pow(3, -1, 7), pow(-3, -5, 7), pow(3, -1, -7), pow(base=2, exp=5, mod=13))
    print(pow(3037000499, 3, 3037000500), pow(3037000500, 7, 3037000501))
    print(pow(123456789012345678, 987654321098765432, 9223372036854775807))
    print(pow(9223372036854775806, 9223372036854775807, 9223372036854775807))
    print(pow(2, 9223372036854775807, 9223372036854775783))
    print(pow(-9223372036854775807, 3, -9223372036854775806))
    print(pow(1234567891011, -1, 9223372036854775783))
    print(pow(i32(7), u8(5), i16(11)))
";
    prints("built-ins-pow-modulus", program, PYTHON_MODULAR).unwrap();
}

/// What CPython prints for [`pow_with_a_modulus_is_exact`].
const PYTHON_MODULAR: &str = "959082 2 -2 0 0\n\
5 4 -2 6\n\
3037000499 3037000500\n\
2998304701354303461\n\
9223372036854775806\n\
33554432\n\
-1\n\
7549760666696530033\n\
10\n";

/// `math.isclose` compares any two real numbers as floats, with CPython's rules for infinities,
/// NaN and zero.
#[test]
fn isclose_gives_what_python_gives() {
    let program = "\
import math
from math import inf, isclose, nan


def main():
    print(0.1 + 0.2 == 0.3, isclose(0.1 + 0.2, 0.3), math.isclose(1.0, 1.0 + 1e-8))
    print(isclose(1e-12, 0.0), isclose(1e-12, 0.0, abs_tol=1e-9), isclose(0.0, -0.0))
    print(isclose(9.79, 9.81, rel_tol=0.01), isclose(1.0, 2.0, rel_tol=0.5), isclose(2, 1, rel_tol=0.5))
    print(isclose(inf, inf), isclose(inf, -inf), isclose(inf, 1.0, rel_tol=2.0), isclose(nan, nan))
    n = 3
    print(isclose(n, 3.0), isclose(n, 4), isclose(b=3, a=n), isclose(f32(0.1), 0.1))
    print(isclose(f32(0.1), 0.1, rel_tol=1e-6, abs_tol=0))
";
    prints(
        "built-ins-isclose",
        program,
        "False True False\n\
         False True True\n\
         True True True\n\
         True False False False\n\
         True False True False\n\
         True\n",
    )
    .unwrap();
}

/// Where Python raises, these panic and say why: `divmod` as `//` does, the others in the words of
/// Python's error.
#[test]
fn mistakes_panic_and_say_why() {
    build_runtime();
    for (name, call, said) in [
        ("zero", "divmod(n, n - 1)", "integer division by zero"),
        (
            "modulus",
            "pow(2, 3, n - 1)",
            "pow() 3rd argument cannot be 0",
        ),
        (
            "inverse",
            "pow(2, -n, 4)",
            "base is not invertible for the given modulus",
        ),
        (
            "tolerance",
            "isclose(1.0, 1.0, rel_tol=-1.0)",
            "tolerances must be non-negative",
        ),
    ] {
        let program =
            format!("from math import isclose\n\n\ndef main():\n    n = 1\n    print({call})\n");
        let directory = package(&format!("built-ins-{name}"), &[("main.byn", &program)]).unwrap();
        let ran = Command::new(BARYON)
            .arg("run")
            .arg(directory.join("package"))
            .output()
            .unwrap();
        assert_eq!(ran.status.code(), Some(101), "{call}");
        let report = panic_report(&ran);
        assert!(report.contains(said), "{call}: {report}");
    }
}

/// `float` and `int` of a literal that writes a number are that number: nothing to `try`, and a
/// constant where one is needed. Other text is read as the program runs (roadmap 1.7.121.6).
#[test]
fn a_number_written_as_text_is_a_constant() {
    let program = r#"
INF: Final = float("inf")
MISSING: Final[float] = float("nan")
LOW: Final = -float("Infinity")
SIDE: Final = int("4")


def smallest(xs: list[float], start: float = float("inf")) -> float:
    for x in xs:
        start = min(start, x)
    return start


def main():
    print(smallest([3.0, 2.0]), smallest([]), INF, MISSING, LOW, SIDE * 2)
    print(float("1.5") + 1.0, float('-inf'), int("-42") // 5, float("nan") != float("nan"))
    print([float("NaN"), 1.0], float("1e400"), float("0.1"), f"{float('+7')}")
    grid: Fixed[f64, (SIDE,)] = Fixed[f64, (SIDE,)].zeros()
    print(len(grid))
    try:
        print(float("2.5"))
        print(float(" 1_0.5 "))
        print(float("abc"))
    except ValueError as error:
        print(error.message)
"#;
    prints(
        "built-ins-number-literals",
        program,
        "2.0 inf inf nan -inf 8\n\
         2.5 -inf -9 True\n\
         [nan, 1.0] inf 0.1 7.0\n\
         4\n\
         2.5\n\
         10.5\n\
         could not convert string to float: 'abc'\n",
    )
    .unwrap();
}

/// `hex`, `bin` and `oct` of integers of every size, and `int(text, base)` of 34 texts in six
/// bases: the expected text is what CPython prints, with a `ValueError` where a number passes 64
/// bits (roadmap 1.7.154).
#[test]
fn numbers_in_other_bases_are_pythons() {
    prints(
        "built-ins-bases",
        include_str!("../fixtures/number_bases/main.byn"),
        include_str!("../fixtures/number_bases/expected.txt"),
    )
    .unwrap();
}
