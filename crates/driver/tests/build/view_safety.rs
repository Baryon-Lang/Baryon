//! Memory safety of array shapes and views (decision 0074, roadmap 1.9.92 and 1.9.99): lengths
//! whose product overflows an `int` panic in debug and release builds alike, rather than
//! wrapping to a size that passes and lets the view reach past the array; a new array with two
//! negative lengths, whose product is positive, panics as one with one negative length does;
//! and views read, written, sliced and passed to calls run under Valgrind, where there is one,
//! with nothing read out of bounds, after it is freed, or lost.
use super::{BARYON, baryon_build, build_runtime, package, panic_report, stderr};
use std::process::Command;

/// The panic for lengths that are negative or whose product overflows.
const INVALID: &str = "panic: cannot reshape an array of size 4: a length of the new shape is \
                       negative, or the lengths' product does not fit in an int\n  \
                       --> main.byn:7:10\n";

/// `4 * (2**62 + 1)` wraps to 4, the array's size, in either order, and so does
/// `2**32 * 2**32 * 4`; each panics in a debug and a release build, since the reshape check
/// is not an overflow check a release build drops. Negative lengths whose product is the
/// size panic the same way.
#[test]
fn lengths_whose_product_overflows_panic() {
    build_runtime();
    for (name, lengths) in [
        ("reshape-wraps-last", "4, 4611686018427387905"),
        ("reshape-wraps-first", "4611686018427387905, 4"),
        ("reshape-wraps-three", "4294967296, 4294967296, 4"),
        ("reshape-negative-four", "-2, -2"),
    ] {
        let rank = lengths.split(',').count();
        let program = format!(
            "def show(b: Array[f64, {rank}]):\n    print(b.shape)\n\n\n\
             def main():\n    a = Array([1.0, 2.0, 3.0, 4.0])\n    show(a.reshape({lengths}))\n"
        );
        let directory = package(name, &[("main.byn", &program)]).unwrap();
        for mode in [&["run"][..], &["run", "--release"][..]] {
            let ran = Command::new(BARYON)
                .args(mode)
                .arg(directory.join("package"))
                .output()
                .unwrap();
            assert_eq!(
                (ran.status.code(), panic_report(&ran).as_str()),
                (Some(101), INVALID),
                "{name} {mode:?}: {}",
                String::from_utf8_lossy(&ran.stdout)
            );
        }
    }
}

/// `Array.ones((m * 2, m * 4))` and `Array.zeros((m, m * 4))` with `m` = -1 have a positive
/// element count, 8 and 4, but negative lengths; each panics naming the first negative
/// length, in a debug and a release build, instead of building a header with negative
/// lengths over memory that was never written.
#[test]
fn new_arrays_with_negative_lengths_panic() {
    build_runtime();
    for (name, call, length) in [
        ("ones-two-negative", "Array.ones((m * 2, m * 4))", -2),
        ("zeros-two-negative", "Array.zeros((m, m * 4))", -1),
        ("zeros-last-negative", "Array.zeros((3, 2, m * 4))", -4),
    ] {
        let program = format!(
            "def neg() -> i64:\n    return -1\n\n\n\
             def main():\n    m = neg()\n    a = {call}\n    print(a.shape)\n"
        );
        let directory = package(name, &[("main.byn", &program)]).unwrap();
        let expected = format!("panic: array length {length} is negative\n  --> main.byn:7:9\n");
        for mode in [&["run"][..], &["run", "--release"][..]] {
            let ran = Command::new(BARYON)
                .args(mode)
                .arg(directory.join("package"))
                .output()
                .unwrap();
            assert_eq!(
                (ran.status.code(), panic_report(&ran)),
                (Some(101), expected.clone()),
                "{name} {mode:?}"
            );
        }
    }
}

/// Views read, written, sliced, transposed again and passed to read-only and `InOut`
/// parameters, of an array that is then replaced, in a loop, so the old array is freed while
/// no view of it is left. Under Valgrind, where there is one, nothing is read out of bounds
/// or after it is freed, and nothing is lost.
#[test]
fn views_run_clean_under_valgrind() {
    let ran = clean_run("view-safety", PROGRAM).unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), OUTPUT);
}

/// An argument after an `InOut` view that raises, as `bump(x[1:20], fail(1))` does, leaves no
/// copy of the view behind (roadmap 1.9.142): one view, a view of each of two arrays, a
/// rank-2 view, and a method's view argument. The copies were made as the arguments were
/// computed and dropped only after the call, which the raise skipped, so each leaked.
#[test]
fn a_raise_after_an_in_out_view_leaves_no_copy() {
    let ran = clean_run("view-raise", RAISE).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "caught\n1.0 1.0 0.0 0.0 1.0 1.0\n"
    );
}

/// Builds `program` as package `name` and runs it under Valgrind, where there is one, which
/// fails it on a bad read or write or a definite leak; the run writes nothing to standard
/// error and exits with 0.
///
/// # Errors
///
/// Fails when the package cannot be written, or the compiler or the program cannot be started.
fn clean_run(name: &str, program: &str) -> std::io::Result<std::process::Output> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let ran = if there {
        Command::new("valgrind")
            .args([
                "--quiet",
                "--error-exitcode=99",
                "--leak-check=full",
                "--errors-for-leak-kinds=definite",
                "--show-leak-kinds=definite",
            ])
            .arg(&executable)
            .output()?
    } else {
        Command::new(&executable).output()?
    };
    assert_eq!(stderr(&ran), "");
    assert_eq!(ran.status.code(), Some(0));
    Ok(ran)
}

/// The program of [`views_run_clean_under_valgrind`].
const PROGRAM: &str = "\
def total(a: Array[f64, 2]) -> f64:
    return a.sum()


def scale(a: InOut[Array[f64, 2]], by: f64):
    a *= by


def replace(a: InOut[Array[f64, 2]]):
    a = Array([[0.0, 0.0], [0.0, 0.0], [0.0, 0.0]])


def main():
    m = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    for step in range(3):
        print(total(m.reshape(2, 3).T), m.reshape(3, 2).T[1, :])
        scale(m.reshape(3, 2), 2.0)
        replace(m.reshape(2, 3).T)
        m.reshape(2, 3)[:, 1:] = m.reshape(3, 2).T[:, :2]
        m = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0]) * float(step + 2)
    print(m)
    empty = Array([1.0, 2.0])[0:0].copy()
    print(empty.reshape(0, 5).shape)
";

/// What [`PROGRAM`] prints.
const OUTPUT: &str = "\
21.0 [2. 4. 6.]
42.0 [ 4.  8. 12.]
63.0 [ 6. 12. 18.]
[ 4.  8. 12. 16. 20. 24.]
(0, 5)
";

/// Sizes at the ends of `int` (roadmap 1.9.191, 1.9.122 and 1.9.123), in a debug and a
/// release build: a slice whose step is `int`'s largest or smallest takes one element, where
/// forming `distance + step - 1` wrapped to an empty slice; and `Array.arange` over most of
/// `int`'s range holds the numbers `NumPy` gives, where `stop - start` wrapped to an empty
/// array. Every line is what `NumPy` prints.
#[test]
fn sizes_at_the_ends_of_int_are_counted() {
    let program = "\
def p(k: i64) -> i64:
    return 2 ** k


def main():
    a = Array([1.0, 2.0, 3.0, 4.0, 5.0])
    big = p(62) + (p(62) - 1)
    print(a[::big], a[::-big], a[::-big - 1], a[1::big], a[3::-big - 1])
    print(a[::2], a[::-2], a[1:4:2], a[4:0:-3], a[::3], a[2:2:2], a[3:1:2])
    print(Array.arange(-p(62) * 2, big, p(62)))
    print(Array.arange(p(62), -p(62) * 2, -p(62)))
    print(Array.arange(2, 11, 3), Array.arange(10, 1, -4), Array.arange(-7, -1, 5))
";
    let expected = "\
[1.] [5.] [5.] [2.] [4.]
[1. 3. 5.] [5. 3. 1.] [2. 4.] [5. 2.] [1. 4.] [] []
[-9223372036854775808 -4611686018427387904                    0
  4611686018427387904]
[ 4611686018427387904                    0 -4611686018427387904]
[2 5 8] [10  6  2] [-7 -2]
";
    let directory = package("int-ends", &[("main.byn", program)]).unwrap();
    for mode in [&["run"][..], &["run", "--release"][..]] {
        let ran = Command::new(BARYON)
            .args(mode)
            .arg(directory.join("package"))
            .output()
            .unwrap();
        assert_eq!(stderr(&ran), "", "{mode:?}");
        assert_eq!(String::from_utf8_lossy(&ran.stdout), expected, "{mode:?}");
    }
}

/// A count past `int` panics in a release build too (roadmap 1.9.122 and 1.9.123): four
/// copies of an array of 2⁶² empty rows joined along the rows, whose length summed to 2⁶⁴
/// and wrapped to 0, and `Array.arange` with step 1 over more than 2⁶³ numbers.
#[test]
fn counts_past_int_panic_in_a_release_build() {
    build_runtime();
    for (name, line, report) in [
        (
            "join-past-int",
            "x = Array.zeros((p(62), 0))\n    print(Array.concatenate([x, x, x, x]).shape)",
            "panic: array length -9223372036854775808 is negative\n  --> main.byn:7:11\n",
        ),
        (
            "arange-past-int",
            "print(Array.arange(-p(62) * 2, p(62), 1).shape)",
            "panic: assertion failed: starts >= 0 or stops <= 9223372036854775807 + starts, \
             \"arange holds too many numbers\"\n  --> <std>/arrays.byn:306:5\n",
        ),
    ] {
        let program =
            format!("def p(k: i64) -> i64:\n    return 2 ** k\n\n\ndef main():\n    {line}\n");
        let directory = package(name, &[("main.byn", &program)]).unwrap();
        let ran = Command::new(BARYON)
            .args(["run", "--release"])
            .arg(directory.join("package"))
            .output()
            .unwrap();
        assert_eq!(
            (ran.status.code(), panic_report(&ran)),
            (Some(101), report.to_owned()),
            "{name}"
        );
    }
}
/// The program of [`a_raise_after_an_in_out_view_leaves_no_copy`].
const RAISE: &str = r#"class Box(Struct):
    n: i64

    def poke(self, a: InOut[Array[f64, 1]], k: i64):
        a[0] += f64(k)


def bump(a: InOut[Array[f64, 1]], k: i64):
    a[0] += 1.0


def two(a: InOut[Array[f64, 1]], b: InOut[Array[f64, 1]], k: i64):
    a[0] += 1.0
    b[0] += 1.0


def rows(g: InOut[Array[f64, 2]], k: i64):
    g[0, 0] += 1.0


def failn(i: i64) -> Raises[i64, ValueError]:
    if i > 0:
        raise ValueError("no")
    return i


def main():
    x = Array.zeros(40)
    g = Array.zeros((4, 5))
    bx = Box(1)
    for i in range(2):
        try:
            bump(x[1:20], failn(i))
            two(x[0:3], g[0, :], failn(i))
            rows(g[1:, :], failn(i))
            bx.poke(x[3:9], failn(i))
        except ValueError:
            print("caught")
    print(x[0], x[1], x[3], x[5], g[1, 0], g[0, 0])
"#;
