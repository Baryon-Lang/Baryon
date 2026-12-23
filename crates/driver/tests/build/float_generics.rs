//! Functions generic over a float type, `[T: Float]`, built at `f32` and `f64` (roadmap
//! 3.10.1), conversions to a type parameter, `T(x)` (roadmap 1.9.59), `**` on one (1.9.70), and
//! padding an unbounded type parameter's value in an f-string (1.9.449).

use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// A function generic over `T: Float` builds at `f32` and at `f64` (roadmap 3.10.1): `math`
/// functions of `T`, `/`, `+=` and `-=` on `T`, `Array.zeros(n, T)` and a comparison of two
/// `T`s. The `f32` instance rounds to `f32`, as its last line shows.
#[test]
fn float_generic_functions_build_at_f32_and_f64() {
    let program = "\
from math import fabs, sqrt


def unit[T: Float](v: Array[T, 1]) -> Array[T, 1]:
    total = v[0] * v[0]
    for j in range(1, len(v)):
        total += v[j] * v[j]
    length = sqrt(total)
    result = Array.zeros(len(v), T)
    largest = fabs(v[0])
    for j in range(len(v)):
        result[j] = v[j] / length
        if fabs(v[j]) > largest:
            largest = fabs(v[j])
    result[0] -= result[0] * 0.0
    return result


def main():
    print(unit(Array([3.0, -4.0])))
    narrow = Array.zeros(3, f32)
    narrow[0] = f32(1.0)
    narrow[1] = f32(1.0)
    narrow[2] = f32(1.0)
    print(unit(narrow))
    print(unit(Array([1.0, 1.0, 1.0])))
";
    let directory = package("float-generics", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[ 0.6 -0.8]\n[0.57735026 0.57735026 0.57735026]\n[0.57735027 0.57735027 0.57735027]\n"
    );
}

/// `T(x)` under `Number` or `Float` builds as the concrete conversion for each type argument
/// (decision 0066, roadmap 1.9.59): a mean divides by `T(len(xs))` at `f64` and `f32`, an
/// integer converts to `i8`, `f32` and `complex128`, a float to `i32` rounding toward zero, and
/// `T(300)` at `i8` panics as `i8(300)` does.
#[test]
fn conversions_to_a_type_parameter_build_as_concrete_conversions() {
    let program = "\
def mean[T: Float](xs: Array[T, 1]) -> T:
    s = T(0)
    for x in xs:
        s += x
    return s / T(len(xs))


def shifted[T: Number](like: T, n: i64) -> T:
    return like + T(n)


def halved[T: Number](like: T, x: f64) -> T:
    return like + T(x / 2.0)


def main():
    a = Array([1.0, 2.0, 4.0])
    b: Array[f32, 1] = Array.zeros((3,))
    b[0] = f32(1.5)
    print(mean(a), mean(b))
    print(shifted(i8(0), 100), shifted(f32(0), 3), shifted(1j, 2), halved(i32(0), 7.0))
    print(shifted(i8(0), 300))
";
    let directory = package("parameter_conversions", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101), "{ran:?}");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "2.3333333333333335 0.5\n100 3.0 (2+1j) 3\n"
    );
    assert_eq!(
        panic_report(&ran),
        "panic: the value does not fit in `i8`\n  --> main.byn:9:19\n"
    );
}

/// A generic struct built with its type arguments written builds as one built from inferred
/// arguments (decision 0066, roadmap 1.9.61): `Box[f64]([])` starts an empty list of `f64`,
/// `Pair[f64](1, 2)` makes its integer literals `f64`, `Pair[i8](3, 4)` makes them `i8`, and a
/// generic function builds `Box[T]([])` at the `T` its argument fixes.
#[test]
fn structs_built_with_written_type_arguments_build() {
    let program = "\
class Pair[T: Number](Struct):
    a: T
    b: T


class Box[T](Struct):
    items: list[T]


def empty[T](like: T) -> Box[T]:
    return Box[T]([])


def main():
    b = Box[f64]([])
    b.items.append(2.5)
    p = Pair[f64](1, 2)
    q = Pair[i8](3, 4)
    e = empty(7)
    e.items.append(7)
    print(len(b.items), b.items, p.a + p.b, q.a + q.b, e.items)
";
    let directory = package("written_constructors", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{ran:?}");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "1 [2.5] 3.0 7 [7]\n");
}

/// `**` on a `T` under `Float` builds as the instance's `math.pow` (roadmap 1.9.70): a norm
/// raises a sum to `T(0.5)` at `f64` and `f32`, and a power of two `T`s and of a `T` and a
/// literal follow the float rules.
#[test]
fn powers_of_a_float_type_parameter_build() {
    let program = "\
def norm[T: Float](xs: Array[T, 1]) -> T:
    s = T(0)
    for x in xs:
        s += x * x
    return s ** T(0.5)


def cube[T: Float](x: T) -> T:
    return x ** 3.0


def main():
    print(norm(Array([3.0, 4.0])))
    narrow = Array.zeros(2, f32)
    narrow[0] = f32(6.0)
    narrow[1] = f32(8.0)
    print(norm(narrow))
    print(cube(2.0), cube(f32(1.5)), cube(-2.0) ** 2.0)
";
    let directory = package("float-generic-powers", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "5.0\n10.0\n8.0 3.375 64.0\n"
    );
}

/// `math.isnan`, `isinf` and `isfinite` of a `T: Float` value build at `f32` as well as `f64`:
/// the `f32` instance once compared in `f64` and failed to compile, which `eig` of an `f32`
/// matrix (roadmap 3.10.7) needs.
#[test]
fn float_classes_of_a_type_parameter_build_at_f32() {
    let program = "\
from math import isfinite, isinf, isnan


def classes[T: Float](x: T) -> tuple[bool, bool, bool]:
    return isnan(x), isinf(x), isfinite(x)


def main():
    narrow: f32 = 1.5
    print(classes(narrow), classes(f32(1e30) * f32(1e30)), classes(2.0))
";
    let directory = package("float-generic-classes", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "(False, False, True) (False, True, False) (False, False, True)\n"
    );
}

/// Fill, alignment and width on an unbounded type parameter's value pad each instance as
/// Python pads that type (roadmap 1.9.449): numbers go right and text left by default.
#[test]
fn padding_an_unbounded_type_parameter_value_builds_for_each_instance() {
    let program = r#"
def padded[T](x: T) -> str:
    return f"[{x:6}][{x:>6}][{x:*^9}]"


def main():
    print(padded(7), padded(2.5), padded(f"ab{1}"), padded(True), padded(u8(3)))
"#;
    let directory = package("generic-padding", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[     7][     7][****7****] [   2.5][   2.5][***2.5***] [ab1   ][   ab1][***ab1***] \
         [     1][     1][****1****] [     3][     3][****3****]\n"
    );
}

/// An integer literal in a generic body, `value + 300`, or a generic default, `k: T = 300`,
/// is the conversion `T(300)` at each instance: it fits a wider type and panics where it does
/// not, "the value does not fit in `u8`" (roadmap 1.9.475, issue #1629). Before, `u8` kept the
/// literal's low bits, so `bump(u8(1))` gave `45` and `below(u8(200))` was `False`.
#[test]
fn a_generic_literal_converts_with_a_check_at_each_instance() {
    let program = "\
def bump[T: Number](value: T) -> T:
    return value + 300


def below[T: Number](value: T) -> bool:
    return value < 300


def add[T: Number](value: T, k: T = 300) -> T:
    return value + k


def main():
    print(bump(5), below(5), bump(1.5), bump(i16(1)), add(1), add(2.5), add(2j))
    print(add(u8(1), u8(2)))
    print(below(u8(200)))
";
    let directory = package("generic_literals", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101), "{ran:?}");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "305 True 301.5 301 301 302.5 (300+2j)\n3\n"
    );
    assert_eq!(
        panic_report(&ran),
        "panic: the value does not fit in `u8`\n  --> main.byn:6:20\n"
    );
}

/// The operators and built-ins a float takes, on a value and a list of a `Float` type parameter
/// (roadmap 1.7.32): most stopped the build. The same text with `f64`, then `f32`, written for
/// `T` must print the same, NaN, infinities and the signs of zeros included. Only the literal in
/// `max(a, 0.5)` is converted by hand there, since `f32` code must do so.
#[test]
fn a_float_parameter_does_what_the_float_does() {
    let functions = "\
def show[T: Float](a: T, b: T):
    print(abs(a), a // b, a % b, round(a, 1), min(a, b), max(a, 0.5), -a // 2, a % 1.5)
    c = a
    c //= b
    d = a
    d %= b
    print(c, d)


def lists[T: Float](xs: list[T], x: T):
    print(min(xs), max(xs), sorted(xs), sorted(xs, reverse=True))
    print(x in xs, x not in xs, 0.1 in xs, 2 in xs, x in [x, x])
    print(sum(xs), sum(xs, x), sum(xs, start=x), sum([abs(v) for v in xs]))


def arrays[T: Float](xs: Array[T, 1]):
    print(sum(xs), xs.sum(), min(xs), max(xs))
";
    let written = |float: &str| {
        functions
            .replace("[T: Float]", "")
            .replace("[T]", &format!("[{float}]"))
            .replace("[T, 1]", &format!("[{float}, 1]"))
            .replace(": T", &format!(": {float}"))
            .replace("max(a, 0.5)", &format!("max(a, {float}(0.5))"))
    };
    let main = |float: &str| {
        format!(
            "

def main():
    for (a, b) in [(-7.35, 2.1), (7.25, -2.0), (0.0, -3.0), (-0.0, 3.0), (nan, 1.0), (inf, 1.0)]:
        show({float}(a), {float}(b))
    xs: list[{float}] = [0.1, 2.0, -3.5]
    lists(xs, 2.0)
    ys: list[{float}] = [{float}(nan), 2.0, 1.0]
    lists(ys, {float}(nan))
    zs: Array[{float}, 1] = Array([0.1, 0.2, 0.3])
    arrays(zs)
"
        )
    };
    for float in ["f64", "f32"] {
        let printed = |name: &str, functions: &str| {
            let text = format!("from math import inf, nan\n\n\n{functions}{}", main(float));
            let directory = package(&format!("{name}-{float}"), &[("main.byn", &text)]).unwrap();
            let (output, program) = baryon_build(&directory).unwrap();
            assert!(output.status.success(), "{}", stderr(&output));
            let ran = Command::new(&program).output().unwrap();
            assert!(ran.status.success(), "{}", stderr(&ran));
            String::from_utf8_lossy(&ran.stdout).into_owned()
        };
        let generic = printed("float-parameter", functions);
        assert_eq!(generic, printed("float-written", &written(float)));
        assert_eq!(generic.lines().count(), 19, "{generic}");
        assert!(generic.starts_with("7.35 -4.0 1.0"), "{generic}");
    }
}
