//! Loops that convert floats and integers to a narrower type, whose check runs after the loop
//! (roadmap 2.14): a value that does not fit still stops the program with the same message at the
//! same line, before anything the program prints after it.

use super::{BARYON, build_runtime, package, panic_report, stderr};
use std::process::Command;

/// Each case is chosen by the program's argument. What it prints before the loop shows; what it
/// would print after a lost value must not.
const PROGRAM: &str = r#"import sys
from math import inf, nan


def narrow(x: Array[f32, 1], out: InOut[Array[u8, 1]]) -> None:
    for i in range(len(x)):
        out[i] = u8(x[i])


def clamped(x: Array[f64, 1], out: InOut[Array[i32, 1]]) -> f64:
    total = 0.0
    for i in range(len(x)):
        value = x[i]
        if value > 1000.0:
            value = 1000.0
        out[i] = i32(value)
        total += value
    return total


def two(x: Array[f64, 1], out: InOut[Array[i16, 1]]) -> int:
    total = 0
    for i in range(len(x)):
        out[i] = i16(x[i])
        total += int(x[i] * 2.0)
    return total


def shorter(x: Array[i64, 1], out: InOut[Array[i8, 1]]) -> None:
    for i in range(len(x)):
        out[i] = i8(x[i])


def places(x: Array[f64, 1], counts: InOut[Array[int, 1]]) -> None:
    for i in range(len(x)):
        counts[int(x[i])] += 1


def main() -> None:
    case = sys.argv[1].copy()
    x = Array.zeros(100, f64)
    for i in range(100):
        x[i] = f64(i) + 0.75
    print("before")
    if case == "fits":
        x[7] = -0.999
        bytes_out = Array.zeros(100, u8)
        narrow(x.astype(f32), bytes_out)
        words = Array.zeros(100, i32)
        x[8] = 5.0e9
        total = clamped(x, words)
        print(total, i64(words.sum()), bytes_out[:9], bytes_out[97:])
    elif case == "f32":
        x[50] = 256.0
        narrow(x.astype(f32), Array.zeros(100, u8))
    elif case == "nan":
        x[99] = nan
        print(clamped(x, Array.zeros(100, i32)))
    elif case == "infinity":
        x[0] = -inf
        print(clamped(x, Array.zeros(100, i32)))
    elif case == "first":
        x[60] = 40000.0
        x[61] = nan
        print(two(x, Array.zeros(100, i16)))
    elif case == "second":
        x[60] = 1.0e300
        x[59] = 3.0e4
        x[58] = 32767.5
        print(two(x[:60], Array.zeros(60, i16)))
        x[57] = 1.0e300
        print(two(x[57:], Array.zeros(43, i16)))
    elif case == "integer":
        numbers = x.astype(int)
        numbers[33] = -129
        shorter(numbers, Array.zeros(100, i8))
    elif case == "astype":
        x[2] = -1.0
        print(x.astype(u16)[0])
    else:
        x[3] = 1.0e30
        places(x, Array.zeros(100, int))
    print("after")
"#;

/// Debug and release builds, and a release loop long enough to be run several passes at once.
#[test]
fn a_lost_value_stops_at_its_own_line() {
    build_runtime();
    let directory = package("late-conversions", &[("main.byn", PROGRAM)]).unwrap();
    let line = |needle: &str| {
        let found = PROGRAM.lines().position(|line| line.contains(needle));
        found.unwrap() + 1
    };
    let lost = |to: &str, needle: &str, column: usize| {
        let line = line(needle);
        format!("panic: the value does not fit in `{to}`\n  --> main.byn:{line}:{column}\n")
    };
    let cases = [
        ("f32", lost("u8", "out[i] = u8(x[i])", 21)),
        ("nan", lost("i32", "out[i] = i32(value)", 22)),
        ("infinity", lost("i32", "out[i] = i32(value)", 22)),
        ("first", lost("i16", "out[i] = i16(x[i])", 22)),
        ("second", lost("i16", "out[i] = i16(x[i])", 22)),
        ("integer", lost("i8", "out[i] = i8(x[i])", 21)),
        ("astype", lost("u16", "x.astype(u16)", 15)),
        ("index", lost("i64", "counts[int(x[i])]", 20)),
    ];
    for (mode, name) in [(&[][..], "debug"), (&["--release"][..], "release")] {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).arg("fits").output().unwrap();
        assert!(ran.status.success(), "{}", stderr(&ran));
        assert_eq!(
            String::from_utf8_lossy(&ran.stdout),
            "before\n6007.501 5935 [0 1 2 3 4 5 6 0 8] [97 98 99]\nafter\n"
        );
        for (case, report) in &cases {
            let ran = Command::new(&executable).arg(case).output().unwrap();
            assert_eq!(ran.status.code(), Some(101), "{name} {case}");
            assert_eq!(&panic_report(&ran), report, "{name} {case}");
            let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
            assert!(!printed.contains("after"), "{name} {case}: {printed}");
        }
    }
}
