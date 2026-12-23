//! Small values passed where a call's registers have run out (roadmap 1.9.2120): `bool`s, `i8`s,
//! `u16`s, `i32`s and `f32`s inside a tuple, a struct and an optional, after eight arguments that
//! take the registers of an Arm CPU, and a tuple of ten small values returned. Apple's calling
//! convention packs such values on the stack, so the caller and the function called must agree
//! on where each one is. Apple's `clang` compiles a function with a parallel loop by another path
//! than the rest of a debug build, so some of the functions have one, and some calls cross over.

use super::{BARYON, build_runtime, package, stderr};
use std::io;
use std::process::Command;

/// Functions with more parameters than registers, called with small values that differ from
/// their neighbours, so that one read from another's place shows.
const PROGRAM: &str = r#"class Small(Struct):
    a: bool
    b: bool
    c: i8
    d: u16
    e: f32
    f: bool


def pair(
    a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64, x: tuple[bool, bool],
    y: bool, z: i64,
) -> None:
    print("pair", a + b + c + d + e + f + g + h, x[0], x[1], y, z)


def three(
    a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, x: tuple[bool, i8, bool],
    y: tuple[u16, i32, bool],
) -> None:
    print("three", a + b + c + d + e + f + g, x[0], x[1], x[2], y[0], y[1], y[2])


def fields(
    a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64, s: Small, t: Small,
) -> None:
    print("fields", s.a, s.b, s.c, s.d, s.e, s.f, t.a, t.b, t.c, t.d, t.e, t.f)


def maybe(
    a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64, x: bool | None, y: bool | None,
    z: f32 | None,
) -> None:
    print("maybe", x is None, y is None, z is None)
    if x is not None:
        print(x)
    if y is not None:
        print(y)
    if z is not None:
        print(z)


def given(flag: bool) -> tuple[bool, bool, i8, u16, bool, f32, bool, bool, bool, bool]:
    return flag, not flag, -3, 7, flag, 2.5, flag, not flag, flag, flag


def looped_pair(
    a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64, x: tuple[bool, bool],
    out: InOut[Array[f64, 1]],
) -> None:
    for i in prange(len(out)):
        out[i] = 10.0 * f64(x[0]) + f64(x[1])
    print("looped pair", a + b + c + d + e + f + g + h, x[0], x[1], out)


def looped_fields(
    a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64, s: Small, y: bool | None,
    z: bool | None, out: InOut[Array[f64, 1]],
) -> Raises[bool, ValueError]:
    for i in prange(len(out)):
        out[i] = f64(s.c) + f64(s.d) + f64(s.e)
    print("looped fields", s.a, s.b, s.c, s.d, s.e, s.f, y is None, z is None, out)
    if s.b:
        raise ValueError("raised")
    return s.a


def looped_given(flag: bool) -> tuple[bool, bool, i8, u16, bool, f32, bool, bool, bool, bool]:
    total = 0
    for i in prange(3):
        total += i
    return flag, not flag, i8(total), 7, flag, 2.5, flag, not flag, flag, flag


def looped_caller(count: i64) -> None:
    total = 0
    for i in prange(count):
        total += i
    pair(1, 2, 3, 4, 5, 6, 7, total, (False, True), True, 9)


def main() -> None:
    one = i8(-5)
    pair(1, 2, 3, 4, 5, 6, 7, 8, (False, True), True, 9)
    pair(1, 2, 3, 4, 5, 6, 7, 8, (True, False), False, 9)
    three(1, 2, 3, 4, 5, 6, 7, (False, one, True), (u16(9), i32(-70000), True))
    fields(
        1, 2, 3, 4, 5, 6, 7, 8, Small(False, True, one, u16(500), f32(1.5), True),
        Small(True, False, one, u16(600), f32(2.5), False),
    )
    maybe(1, 2, 3, 4, 5, 6, 7, 8, False, True, f32(1.5))
    maybe(1, 2, 3, 4, 5, 6, 7, 8, None, True, None)
    print(given(True))
    print(given(False))
    out: Array[f64, 1] = Array.zeros(2)
    looped_pair(1, 2, 3, 4, 5, 6, 7, 8, (False, True), out)
    looped_pair(1, 2, 3, 4, 5, 6, 7, 8, (True, False), out)
    for flag in [True, False]:
        try:
            small = Small(not flag, flag, one, u16(500), f32(1.5), True)
            print(looped_fields(1, 2, 3, 4, 5, 6, 7, 8, small, None, flag, out))
        except ValueError as error:
            print(error.message)
    print(looped_given(True))
    print(looped_given(False))
    looped_caller(4)
"#;

/// What [`PROGRAM`] prints.
const PRINTED: &str = "\
pair 36 False True True 9
pair 36 True False False 9
three 28 False -5 True 9 -70000 True
fields False True -5 500 1.5 True True False -5 600 2.5 False
maybe False False False
False
True
1.5
maybe True False True
True
(True, False, -3, 7, True, 2.5, True, False, True, True)
(False, True, -3, 7, False, 2.5, False, True, False, False)
looped pair 36 False True [1. 1.]
looped pair 36 True False [10. 10.]
looped fields False True -5 500 1.5 True True False [496.5 496.5]
raised
looped fields True False -5 500 1.5 True True False [496.5 496.5]
True
(True, False, 3, 7, True, 2.5, True, False, True, True)
(False, True, 3, 7, False, 2.5, False, True, False, False)
pair 34 False True True 9
";

/// Every small value arrives as it was passed or returned, in a debug build and a `--release` one.
///
/// # Errors
///
/// When writing the package or starting `baryon` fails.
#[test]
fn small_values_past_the_registers_arrive_whole() -> io::Result<()> {
    build_runtime();
    let directory = package("stack-values", &[("main.byn", PROGRAM)])?;
    for arguments in [&["run"][..], &["run", "--release"]] {
        let output = Command::new(BARYON)
            .args(arguments)
            .arg(directory.join("package"))
            .output()?;
        assert!(
            output.status.success(),
            "{arguments:?}: {}",
            stderr(&output)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            PRINTED,
            "{arguments:?}"
        );
    }
    Ok(())
}
