//! Array fusion (roadmap 3.1), built and run: a program written in steps gives the same results
//! and the same panics as the program it is fused into.

use super::{baryon_build, package, panic_report, stderr};
use std::io;
use std::process::Command;

/// Builds `program` as the package `name`, runs it, and returns its exit code, standard output
/// and panic report.
fn run(name: &str, program: &str) -> io::Result<(Option<i32>, String, String)> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output()?;
    Ok((
        run.status.code(),
        String::from_utf8_lossy(&run.stdout).into_owned(),
        panic_report(&run),
    ))
}

/// `t`, `u` and the update of `c` fuse into one loop, inside a `for` loop; the sums are the same
/// to the last digit as the one-expression form's.
#[test]
fn statements_in_steps_compute_what_one_expression_does() {
    let steps = "\
def main():
    a = Array.zeros((1001,))
    for i in range(1001):
        a[i] = i / 1000
    b = Array.fill((1001,), 3.0)
    d = Array.fill((1001,), 0.5)
    c = Array.zeros((1001,))
    for _ in range(10):
        t = a * b
        u = t + d
        c = u * 0.5 + c * 0.25
    print(c.sum())
";
    let expression = steps.replace(
        "        t = a * b\n        u = t + d\n        c = u * 0.5 + c * 0.25\n",
        "        c = (a * b + d) * 0.5 + c * 0.25\n",
    );
    let fused = run("fusion-steps", steps).unwrap();
    let written = run("fusion-expression", &expression).unwrap();
    assert_eq!(fused, written);
    assert_eq!(fused.0, Some(0));
}

/// `t = a * b` with `b` shorter than `a` panics at `t`'s line, before `c = t + d` runs, as it
/// does when nothing is fused; with `d` the short one instead, the panic is at `c`'s line.
#[test]
fn a_fused_statement_panics_at_its_own_line() {
    let program = "\
def main():
    a = Array.zeros((4,))
    b = Array.zeros((3,))
    d = Array.zeros((3,))
    t = a * b
    c = t + d
    print(c.sum())
";
    let (code, stdout, report) = run("fusion-panic", program).unwrap();
    assert_eq!(code, Some(101));
    assert_eq!(stdout, "");
    assert_eq!(
        report,
        "panic: array lengths differ in dimension 0: 4 and 3\n  --> main.byn:5:9\n"
    );

    let later = program.replace("Array.zeros((3,))\n    d", "Array.zeros((4,))\n    d");
    let (code, _, report) = run("fusion-panic-later", &later).unwrap();
    assert_eq!(code, Some(101));
    assert_eq!(
        report,
        "panic: array lengths differ in dimension 0: 4 and 3\n  --> main.byn:6:9\n"
    );
}

/// The driver runs fusion: `t = a * b` then `t + a` allocates one array, the result, as
/// `a * b + a` does. An integer array is not fused, so it allocates two.
#[test]
fn the_driver_fuses_temporaries() {
    // Calls of the runtime's array allocation in the compiled LLVM module.
    let allocations = |program: &str| {
        let mut session = driver::Session::new();
        session.add_file("main.byn", program).unwrap();
        assert!(session.check().is_empty());
        let module = session.compile(None, driver::Profile::Debug).unwrap();
        module.matches("call ptr @baryon_rt_allocate_array").count()
    };
    let floats = "\
def f(a: Array[f64, 1], b: Array[f64, 1]) -> Array[f64, 1]:
    t = a * b
    return t + a


def main():
    print(f(Array.zeros((2,)), Array.zeros((2,))).sum())
";
    let integers = floats
        .replace("f64", "i64")
        .replace("zeros((2,))", "zeros((2,), dtype=i64)");
    assert_eq!(
        allocations(floats),
        allocations(&floats.replace("t = a * b\n    return t + a", "return a * b + a"))
    );
    assert_eq!(allocations(&integers), allocations(floats) + 1);
}

/// `x += k * d` and `d = r + k * d` write into `x` and `d` in place: the update allocates
/// nothing when broadcasting keeps the target's shape, and the results are the same to the last
/// digit. So does `x = d + x * 0.5` on an `InOut` parameter.
#[test]
fn updates_write_in_place_with_the_same_results() {
    let program = "\
def update(x: InOut[Array[f64, 1]], d: Array[f64, 1]):
    x = d + x * 0.5


def main():
    x = Array.zeros((5,))
    d = Array.fill((5,), 1.0)
    r = Array.fill((5,), 2.0)
    for _ in range(3):
        x += 0.5 * d
        r -= 0.25 * d
        d = r + 0.5 * d
    update(x, d)
    print(x.sum(), r.sum(), d.sum())
";
    let (code, stdout, report) = run("fusion-in-place", program).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(stdout, "15.78125 3.046875 8.828125\n");

    let mut session = driver::Session::new();
    session.add_file("main.byn", program).unwrap();
    assert!(session.check().is_empty());
    let module = session.compile(None, driver::Profile::Debug).unwrap();
    // `zeros`, whose memory the runtime zeroes; the two `fill`s, and one in each update that
    // reads another array: kept as it was for when broadcasting would make the result larger than
    // the target, which never happens here, so neither runs.
    let calls = |name: &str| module.matches(&format!("call ptr @{name}(")).count();
    assert_eq!(calls("baryon_rt_allocate_zeroed_array"), 1);
    assert_eq!(calls("baryon_rt_allocate_array"), 4);
}

/// An update in place checks the lengths as the update as written does: `x = d + x` with `x`
/// shorter than `d` reports `d`'s length as expected and `x`'s as found, before writing.
#[test]
fn an_update_in_place_panics_as_written() {
    let program = "\
def main():
    x = Array.zeros((3,))
    d = Array.zeros((4,))
    x = d + x
    print(x.sum())
";
    let (code, _, report) = run("fusion-in-place-panic", program).unwrap();
    assert_eq!(code, Some(101));
    assert_eq!(
        report,
        "panic: array lengths differ in dimension 0: 4 and 3\n  --> main.byn:4:9\n"
    );
}

/// A float array expression that holds integer arithmetic stays its own statement, so its
/// division by zero panics even when the reader has no elements (roadmap 1.9.1133, Neon's
/// issue #1551). Fused, it ran once for each element of `t + d`, which is none.
#[test]
fn integer_arithmetic_inside_a_float_expression_is_not_fused() {
    let program = "\
import math


def main():
    a = Array([10])
    b = Array([0])
    d = Array.zeros(0)
    t = math.sin(a // b)
    c = t + d
    print(c)
";
    let (code, stdout, report) = run("fusion-integer-inside", program).unwrap();
    assert_eq!((code, stdout.as_str()), (Some(101), ""));
    assert_eq!(
        report,
        "panic: integer division by zero\n  --> main.byn:8:9\n"
    );
}

/// `math.floor` of a float array gives integers, and converting a NaN panics; nested in a
/// float call, the temporary stays its own statement, so it panics even when the reader has no
/// elements (roadmap 1.9.471, issue #1625). Fused, it never ran.
#[test]
fn a_float_to_integer_call_inside_a_float_expression_is_not_fused() {
    let program = "\
import math


def main():
    values = Array([math.nan])
    none = Array.zeros(0)
    roots = math.sqrt(math.floor(values))
    total = roots + none
    print(total)
";
    let (code, stdout, report) = run("fusion-floor-inside", program).unwrap();
    assert_eq!((code, stdout.as_str()), (Some(101), ""));
    assert_eq!(
        report,
        "panic: the value does not fit in `i64`\n  --> main.byn:7:13\n"
    );
}

/// The integer part of a float array expression is computed in integers (roadmap 1.9.472,
/// issue #1626): `big - k` keeps every bit, `c % 2` is an integer remainder, and `5 // zero`
/// panics; in a `Fixed` matrix, a view, an in-place operator, a frame's columns and an array
/// with missing values too. Before, each took the outer float type.
#[test]
fn the_integer_part_of_a_float_expression_stays_integer() {
    let program = "\
IMat2 = Fixed[i64, (2, 2)]
Mat2 = Fixed[f64, (2, 2)]


def main():
    half = Array([0.5])
    big = Array([9007199254740993])
    zero = Array([0])
    print(half + (big - 9007199254740992))
    print(half + (big % 2))
    print(half * -(big - 9007199254740994))
    k = IMat2.zeros()
    k[0, 0] = 9007199254740993
    m = Mat2.zeros() + (k - 9007199254740992)
    print(m[0, 0])
    c = Array([9007199254740993, 3, 9007199254740995])
    print(Array([0.5, 0.5]) + (c[::2] - 9007199254740992))
    a = Array([0.5])
    a += big - 9007199254740992
    print(a)
    df = DataFrame({\"half\": half.copy(), \"big\": big.copy()})
    print(df.half + (df.big % 2))
    gaps: Array[f64 | None, 1] = Array([0.5, None])
    held: Array[i64 | None, 1] = Array([9007199254740993, 3])
    print(gaps + (held - 9007199254740992))
    print(half + (5 // zero))
";
    let (code, stdout, report) = run("fusion-integer-part", program).unwrap();
    assert_eq!(
        (code, stdout.as_str()),
        (
            Some(101),
            "[1.5]\n[1.5]\n[0.5]\n1.0\n[1.5 3.5]\n[1.5]\n[1.5]\n[1.5 None]\n"
        )
    );
    assert_eq!(
        report,
        "panic: integer division by zero\n  --> main.byn:26:11\n"
    );
}

/// Expressions that read copies of arrays of two dimensions, in places where reading the array
/// itself must give what its copy would: the statement writes the array, a function changes it
/// after the copy, the array is a view or is updated in a loop.
const COPIES: &str = "\
def raised(x: InOut[Array[f64, 2]]) -> None:
    x += 100.0


def scaled(x: Array[f64, 2]) -> Array[f64, 2]:
    return x.copy() * 3.0


def main() -> None:
    a = Array([[1.0, 2.0], [3.0, 4.0]])
    print((a.astype(f64) * 2.0 + a))
    print((a.copy() / 2.0 - a.astype(float)))
    b = a.copy()
    b = b.astype(f64) * 2.0 + b
    print(b)
    b[1:, :] = b[:-1, :].astype(f64) * 2.0
    print(b)
    b[:, ::-1] = b.copy() + 1.0
    print(b)
    b = a.copy()
    c = b.copy()
    raised(b)
    print((c * 1.0 + b))
    c = b.astype(f64) + 0.5
    b[0, 0] = 7.0
    print(c, b)
    print((scaled(a.T).astype(f64) - 1.0))
    b = a[:1, :].copy()
    b = b.copy() + a
    for _ in range(2):
        b = b.copy() * 0.5 + b.T
    print(b)
    small = a.astype(f32)
    print((small.astype(f32) * f32(2.0)), (a.astype(f64) * 2.0).sum())
";

/// A copy that one expression reads gives what the copy itself would (roadmap 3.1.34). The
/// numbers are `NumPy`'s.
#[test]
fn copies_read_in_place_give_the_same() {
    let (code, stdout, report) = run("fusion-copies", COPIES).unwrap();
    assert_eq!((code, report.as_str()), (Some(0), ""));
    assert_eq!(
        stdout,
        "\
[[ 3.  6.]
 [ 9. 12.]]
[[-0.5 -1. ]
 [-1.5 -2. ]]
[[ 3.  6.]
 [ 9. 12.]]
[[ 3.  6.]
 [ 6. 12.]]
[[ 7.  4.]
 [13.  7.]]
[[102. 104.]
 [106. 108.]]
[[101.5 102.5]
 [103.5 104.5]] [[  7. 102.]
 [103. 104.]]
[[ 2.  8.]
 [ 5. 11.]]
[[ 4.5  9. ]
 [ 9.  13.5]]
[[2. 4.]
 [6. 8.]] 20.0
"
    );
}

/// `a.copy() / 2.0` of a variable makes one array, the result, as `a / 2.0` does. Of a borrowed
/// parameter, which may be a view, it makes the copy too.
#[test]
fn copies_read_in_place_are_not_made() {
    let copies = |program: &str| {
        let mut session = driver::Session::new();
        session.add_file("main.byn", program).unwrap();
        assert!(session.check().is_empty());
        let module = session.compile(None, driver::Profile::Debug).unwrap();
        module.matches("call ptr @baryon_rt_allocate_array").count()
    };
    let variable = "\
def main():
    a = Array.zeros((2, 2))
    print((a.copy() / 2.0))
";
    let written = copies(&variable.replace(".copy()", ""));
    assert_eq!(copies(variable), written);
    assert_eq!(copies(&variable.replace("copy()", "astype(f64)")), written);
    let parameter = "\
def half(a: Array[f64, 2]) -> Array[f64, 2]:
    return a.copy() / 2.0


def main():
    print(half(Array.zeros((2, 2))))
";
    let written = copies(&parameter.replace(".copy()", ""));
    assert_eq!(copies(parameter), written + 1);
}
