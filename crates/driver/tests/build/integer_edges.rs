//! Integer operations at the edges of their type that the pre-tag re-scans found unchecked
//! (re-scan R42 and R49): `-x` of an unsigned integer, `x // -1` of a signed type's minimum, and
//! `<<` that shifts bits out of a signed type (roadmap 1.9.429 and 1.9.440). Each overflows as
//! `+` does (decision 0030): a debug build panics naming the operator, `--release` wraps. An
//! unsigned `<<` drops the bits shifted out in both builds, as xorshift generators need.

use super::{BARYON, baryon_build, build_runtime, package, panic_report, stderr};
use std::process::Command;

/// The values that fit; each line of `EDGES` is appended alone, so each panic is tested alone.
const PROGRAM: &str = "\
def negate[T: Number](x: T) -> T:
    return -x


def main() -> None:
    b: u8 = 200
    zero: u8 = 0
    low = -9223372036854775807 - 1
    small: i8 = -128
    k = 62
    a = 3
    one: u8 = 1
    print(-zero, low // 2, small // 1, 1 << k, a << 1, b >> one, a >> 64, b << one)
";

/// Each line overflows in its own way, on line 14 of the program it ends.
const EDGES: [&str; 6] = [
    "    print(-b)\n",
    "    print(low // -1)\n",
    "    print(small // -1)\n",
    "    print(a << k)\n",
    "    print(small << 1)\n",
    "    print(negate(b))\n",
];

/// Runs `PROGRAM`, with the line of `EDGES` at `keep` appended, in a debug build or with
/// `--release`.
///
/// # Errors
///
/// When the package cannot be written or `baryon` cannot be started.
fn run(keep: Option<usize>, release: bool) -> std::io::Result<std::process::Output> {
    build_runtime();
    let edge = keep
        .and_then(|keep| EDGES.get(keep))
        .copied()
        .unwrap_or_default();
    let program = format!("{PROGRAM}{edge}");
    let name = format!("integer-edges-{}-{release}", keep.map_or(9, |keep| keep));
    let directory = package(&name, &[("main.byn", &program)])?;
    let mut arguments = vec!["run"];
    if release {
        arguments.push("--release");
    }
    Command::new(BARYON)
        .args(arguments)
        .arg(directory.join("package"))
        .output()
}

/// The values that fit print as Python prints them; each edge then panics in a debug build
/// with its operator and place.
#[test]
fn debug_builds_panic_at_integer_edges() {
    let fits = run(None, false).unwrap();
    assert_eq!(fits.status.code(), Some(0), "{}", stderr(&fits));
    assert_eq!(
        String::from_utf8_lossy(&fits.stdout),
        "0 -4611686018427387904 -128 4611686018427387904 6 100 0 144\n"
    );
    let cases = [
        ("`-`", "main.byn:14:11"),
        ("`//`", "main.byn:14:11"),
        ("`//`", "main.byn:14:11"),
        ("`<<`", "main.byn:14:11"),
        ("`<<`", "main.byn:14:11"),
        ("`-`", "main.byn:2:12"),
    ];
    for (keep, (operator, location)) in cases.iter().enumerate() {
        let ran = run(Some(keep), false).unwrap();
        assert_eq!(ran.status.code(), Some(101), "{keep}: {}", stderr(&ran));
        assert_eq!(
            panic_report(&ran),
            format!("panic: integer overflow in {operator}\n  --> {location}\n"),
            "{keep}"
        );
    }
}

/// `--release` wraps each edge around in two's complement, as C and Rust's release builds do.
#[test]
fn release_builds_wrap_at_integer_edges() {
    let wrapped = [
        "56",
        "-9223372036854775808",
        "-128",
        "-4611686018427387904",
        "0",
        "56",
    ];
    for (keep, expected) in wrapped.iter().enumerate() {
        let ran = run(Some(keep), true).unwrap();
        assert_eq!(ran.status.code(), Some(0), "{keep}: {}", stderr(&ran));
        let printed = String::from_utf8_lossy(&ran.stdout);
        assert_eq!(printed.lines().nth(1), Some(*expected), "{keep}");
    }
}

/// `round` of a `bool` and of a `Float` type parameter's value, ties to even as Python rounds,
/// and a tuple indexed from its end (roadmap 1.9.431 and 1.9.442): each stopped the build with
/// a value of type `unknown` before. Every line is what Python prints.
#[test]
fn round_of_bool_and_float_parameter_and_tuple_from_the_end() {
    let program = "\
def near[T: Float](x: T) -> i64:
    return round(x)


def main() -> None:
    print(near(2.5), near(3.5), near(f32(-1.5)), round(True), round(False))
    t = (1, \"two\", 3.5)
    print(t[-1], t[-2], t[-3] + t[0])
";
    let directory = package("round-bool-float-parameter", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(ran.status.code(), Some(0), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "2 4 -2 1 0\n3.5 two 2\n"
    );
}

/// A negative shift count panics in both builds, as Python raises `ValueError: negative shift
/// count`; before, the shift gave 0 (roadmap 1.9.440, re-scan R49). Counts of zero or more,
/// and an unsigned count, shift as before.
#[test]
fn a_negative_shift_count_panics_in_every_build() {
    let program = "\
def main() -> None:
    n = -1 + len(f\"\")
    x = 8
    u: u8 = 8
    print(x << 2, x >> 1, u << u8(1), x >> 70, 1 << 0)
    print(x >> n)
";
    for release in [false, true] {
        let name = format!("negative-shift-count-{release}");
        let directory = package(&name, &[("main.byn", program)]).unwrap();
        let mut arguments = vec!["run"];
        if release {
            arguments.push("--release");
        }
        let ran = Command::new(BARYON)
            .args(arguments)
            .arg(directory.join("package"))
            .output()
            .unwrap();
        assert_eq!(ran.status.code(), Some(101), "{release}: {}", stderr(&ran));
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "32 4 16 0 1\n");
        assert_eq!(
            panic_report(&ran),
            "panic: negative shift count\n  --> main.byn:6:11\n",
            "{release}"
        );
    }
}
