//! The core language, built and run (roadmap 1.11.3): programs across modules, where a program
//! starts, arrays, printing, `baryon run`, and the scratch directories these tests build in.

use super::{BARYON, baryon_build, build_runtime, package, panic_report, stderr};
use std::process::Command;

/// A program across two modules compiles, calls between them, and runs to the end; a failed
/// `assert` prints its source and location through the runtime and exits with status 101.
#[test]
fn programs_build_and_run() {
    let directory = package(
        "fibonacci",
        &[
            (
                "numbers/fibonacci.byn",
                "def fibonacci(n: i64) -> i64:\n\
                 \x20   a = 0\n\
                 \x20   b = 1\n\
                 \x20   for i in range(n):\n\
                 \x20       c = a + b\n\
                 \x20       a = b\n\
                 \x20       b = c\n\
                 \x20   return a\n",
            ),
            (
                "main.byn",
                "from numbers.fibonacci import fibonacci\n\
                 \n\
                 \n\
                 def main():\n\
                 \x20   assert fibonacci(10) == 55\n\
                 \x20   assert fibonacci(20) == 6765, \"fibonacci(20)\"\n",
            ),
        ],
    )
    .unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(0), "{}", stderr(&ran));

    let failing = package(
        "panic",
        &[(
            "main.byn",
            "def main():\n    n = 7\n    assert n * 6 == 41, \"arithmetic\"\n",
        )],
    )
    .unwrap();
    let (output, program) = baryon_build(&failing).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "panic: assertion failed: arithmetic\n  --> main.byn:3:5\n"
    );
}

/// A test's scratch directory, with the executable built in it, is gone once the test is done
/// with it, so repeated runs of the suite do not fill the disk.
#[test]
fn scratch_directories_are_removed() {
    let directory = package("scratch", &[("main.byn", "def main():\n    pass\n")]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(program.is_file());
    let path = directory.to_path_buf();
    drop(directory);
    assert!(!path.exists(), "{} was left behind", path.display());
}

/// A package without `main.byn` builds nothing and says why, and so does one whose `main` is in
/// another module: a program starts only at `main.byn`'s.
#[test]
fn programs_start_at_main_byn() {
    let directory = package(
        "no-main",
        &[("main.byn", "def f() -> i64:\n    return 1\n")],
    )
    .unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stderr(&output),
        "error: the package has no `main` function to run\n \
         = note: add `def main():` to `main.byn` at the package's root\n\n"
    );
    assert!(!program.exists());

    let elsewhere = package("main-elsewhere", &[("app.byn", "def main():\n    pass\n")]).unwrap();
    let (output, _) = baryon_build(&elsewhere).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stderr(&output),
        "error: only `main.byn` may define `main`\n \
         --> app.byn:1:5\n  \
         |\n\
         1 | def main():\n  \
         |     ^^^^ only `main.byn` may define `main`\n  \
         = note: a program starts at the `main` function of the `main.byn` at the package's \
         root; rename this function\n\n\
         error: the package has no `main` function to run\n \
         = note: add `def main():` to `main.byn` at the package's root\n\n"
    );
}

/// A `main` with a parameter, or that returns a value, gets one error, which says so. Before, a
/// second one said that the package has no `main` (#3876).
#[test]
fn a_main_of_another_shape_gets_one_error() {
    for (name, text) in [
        ("main-parameter", "def main(a: int):\n    print(a)\n"),
        ("main-result", "def main() -> int:\n    return 1\n"),
    ] {
        let directory = package(name, &[("main.byn", text)]).unwrap();
        let (output, _) = baryon_build(&directory).unwrap();
        assert_eq!(output.status.code(), Some(1));
        let line = text.lines().next().unwrap();
        assert_eq!(
            stderr(&output),
            format!(
                "error: `main` must take no parameters and return `None`\n \
                 --> main.byn:1:5\n  \
                 |\n\
                 1 | {line}\n  \
                 |     ^^^^ `main` must take no parameters and return `None`\n\n"
            )
        );
    }
}

/// Arrays end to end: allocated with run-time lengths, filled, combined with whole-array
/// arithmetic, summed, and freed; a `Fixed` array built and indexed from both ends; and an index
/// one past the end stopped by the bounds check, which names the index, dimension and length.
#[test]
fn array_programs_build_and_run() {
    let program = "\
Vec3 = Fixed[f64, (3,)]


def axpy(a: Array[f64, 1], b: Array[f64, 1]) -> Array[f64, 1]:
    return -a + b * 2


def total(a: Array[f64, 1]) -> f64:
    s = 0.0
    for i in range(len(a)):
        s += a[i]
    return s


def main():
    n = 1000
    a = Array.zeros(n)
    b = Array.zeros(n)
    for i in range(n):
        a[i] = 1.0
        b[i] = f64(i)
    assert total(axpy(a, b)) == 998000.0
    v = Vec3(1.0, 2.0, 3.0)
    assert v[0] + v[-1] == 4.0
    assert a[n] == 0.0
";
    let directory = package("arrays", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "panic: index 1000 is out of range for dimension 0 of length 1000\n  \
         --> main.byn:25:14\n"
    );
}

/// `print` end to end: each argument as Python writes it, separated by spaces, one line per
/// call. A string literal prints as it is; an `f32` prints its own shortest digits.
#[test]
fn programs_print_as_python_does() {
    let program = "\
def mean(a: f64, b: f64) -> f64:
    return (a + b) / 2.0


def main():
    print(\"mean:\", mean(1.0, 2.0))
    print(1e16, 0.1 + 0.2, 1.5e-05, -0.0)
    small: i8 = -5
    large: u32 = 4294967295
    print(small, large, 3 > 2, f32(0.1))
    print()
    print('done')
";
    let directory = package("printing", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "mean: 1.5\n1e+16 0.30000000000000004 1.5e-05 -0.0\n-5 4294967295 True 0.1\n\ndone\n"
    );
}

/// `baryon run` builds the package, runs it with the terminal's output, and exits with the
/// program's own status: the lines it printed reach standard output, then the panic of its
/// failed `assert` exits with 101.
#[test]
fn run_builds_and_runs_with_the_programs_status() {
    let program = "\
def main():
    print(\"started\")
    assert 1 > 2
";
    let directory = package("run", &[("main.byn", program)]).unwrap();
    build_runtime();
    let ran = Command::new(BARYON)
        .arg("run")
        .arg(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "started\n");
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(
        panic_report(&ran),
        "panic: assertion failed: 1 > 2\n  --> main.byn:3:5\n"
    );
}

/// What follows `--` after `baryon run` reaches the program as `sys.argv[1:]`, a later `--` and
/// `baryon`'s own option names included, and options before it are still `baryon`'s. Without the
/// `--` the words are wrong usage, as they are after `--` in a command that runs nothing (roadmap
/// 1.7.86).
#[test]
fn run_hands_the_program_what_follows_the_dashes() {
    let program = "\
import sys


def main():
    print(sys.argv[1:])
";
    let directory = package("run-arguments", &[("main.byn", program)]).unwrap();
    build_runtime();
    let baryon = |before: &[&str], after: &[&str]| {
        Command::new(BARYON)
            .args(before)
            .arg(directory.join("package"))
            .args(after)
            .output()
            .unwrap()
    };
    for (before, after, printed) in [
        (&["run"][..], &["--"][..], "[]\n"),
        (
            &["run", "--timings"],
            &["--", "1", "two words", "", "--release", "-W", "--", "-k"],
            "['1', 'two words', '', '--release', '-W', '--', '-k']\n",
        ),
    ] {
        let ran = baryon(before, after);
        assert_eq!(String::from_utf8_lossy(&ran.stdout), printed);
        assert_eq!(ran.status.code(), Some(0));
        let timed = String::from_utf8_lossy(&ran.stderr).contains("load");
        assert_eq!(timed, before.contains(&"--timings"));
    }
    for (command, after, message) in [
        ("run", &["1", "2"][..], "`1` is no part of the command; "),
        ("check", &["--", "1"], "`baryon check` has no option `--`\n"),
    ] {
        let refused = baryon(&[command], after);
        assert_eq!(refused.status.code(), Some(2));
        let said = String::from_utf8_lossy(&refused.stderr);
        assert!(said.starts_with(&format!("baryon: {message}")), "{said}");
    }
}
