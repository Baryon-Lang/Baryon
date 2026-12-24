//! Parallel code generation (roadmap 2.6): a program with enough code is written as several
//! LLVM modules, one `clang` each, and the results do not change. A release build is split too
//! once it is large, with what its functions know of each other kept (roadmap 2.32).

use super::{BARYON, baryon_build, build_runtime, package, stderr};
use driver::{Profile, Session};
use std::fmt::Write as _;
use std::process::Command;

/// How many copies of the summing function [`program`] writes: about 11 KB of LLVM IR each, so
/// 120 make about 1.3 MB, enough for several modules.
const COPIES: usize = 120;

/// A program of [`COPIES`] functions, each adding `x[i] * x[i] + x[i] / 3.0` over an array in
/// index order and then its own number, and a `main` that prints each one's result.
fn program() -> String {
    let mut text = String::new();
    for copy in 0..COPIES {
        let _ = write!(
            text,
            "def total_{copy}(x: Array[f64, 1]) -> f64:\n    \
             s = 0.0\n    \
             for i in range(len(x)):\n        \
             s += x[i] * x[i] + x[i] / 3.0\n    \
             return s + {copy}.0\n\n\n"
        );
    }
    text.push_str(
        "def main():\n    x = Array.zeros((10,))\n    for i in range(10):\n        \
         x[i] = 0.1 * i\n",
    );
    for copy in 0..COPIES {
        let _ = writeln!(text, "    print(total_{copy}(x))");
    }
    text
}

/// What the program prints: the same additions, in the same order, in Rust. Each result has a
/// fraction, so Rust's shortest form is the one Python's `print` writes.
fn expected() -> String {
    let x: Vec<f64> = (0..10).map(|i| 0.1 * f64::from(i)).collect();
    let mut sum = 0.0;
    for value in &x {
        sum += value * value + value / 3.0;
    }
    let mut text = String::new();
    for copy in 0..COPIES {
        let _ = writeln!(
            text,
            "{}",
            sum + f64::from(u32::try_from(copy).unwrap_or(0))
        );
    }
    text
}

/// Split four ways, the program becomes several modules, and each function is defined in
/// exactly one of them.
#[test]
fn each_function_is_defined_in_one_module() {
    let mut session = Session::new();
    session.add_file("main.byn", program()).unwrap();
    let modules = session.compile_parts(None, Profile::Debug, 4).unwrap();
    assert!(modules.len() > 1, "{} module(s)", modules.len());
    for copy in 0..COPIES {
        let definition = format!("define double @main.total_{copy}(");
        let defining = modules
            .iter()
            .filter(|module| module.contains(&definition))
            .count();
        assert_eq!(defining, 1, "total_{copy}");
    }
}

/// Built split, in a debug and a release build, the program prints what one module would: the
/// float sums keep their order across modules, so every bit is the same.
#[test]
fn split_programs_print_the_same_bits() {
    build_runtime();
    let directory = package("parts", &[("main.byn", &program())]).unwrap();
    let (built, executable) = baryon_build(&directory).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = Command::new(&executable).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected());

    let release = directory.join("release");
    let built = Command::new(BARYON)
        .arg("build")
        .arg("--release")
        .arg(directory.join("package"))
        .arg(&release)
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = Command::new(&release).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected());
}

/// How many functions [`large_program`] writes, of [`LINES`] additions each: about 130 KB of LLVM
/// IR each and 10 MB in all, past the 4 MB at which a release build is split.
const LARGE: usize = 80;

/// How many additions each function of [`large_program`] makes for one element.
const LINES: usize = 40;

/// A program of [`LARGE`] large functions that all call the small `half` and `item`, and a `main`
/// that prints each one's sum over ten numbers. The small `start` has two calls, one in `main` and
/// one in the first large function. With an argument, the last one then reads past the ten.
fn large_program() -> String {
    let mut text = "\
import sys


def half(value: f64) -> f64:
    return value * 0.5


def item(x: Array[f64, 1], i: int) -> f64:
    return x[i]


def start(value: f64) -> f64:
    return value + 0.0


"
    .to_owned();
    for number in 0..LARGE {
        let _ = write!(
            text,
            "def total_{number}(x: Array[f64, 1], count: int) -> f64:\n    s = {}\n    \
             for i in range(count):\n        s += item(x, i) * 0.0\n",
            if number == 0 {
                format!("start({number}.0)")
            } else {
                format!("{number}.0")
            }
        );
        for line in 0..LINES {
            let _ = writeln!(text, "        s += half(x[i]) / {line}.7");
        }
        text.push_str("    return s\n\n\n");
    }
    text.push_str("def main():\n    x = Array.zeros(10)\n");
    text.push_str("    for i in range(10):\n        x[i] = start(0.1 * i)\n");
    for number in 0..LARGE {
        let _ = writeln!(text, "    print(total_{number}(x, 10))");
    }
    text.push_str("    if len(sys.argv) > 1:\n");
    let _ = writeln!(text, "        print(total_{}(x, 11))", LARGE - 1);
    text
}

/// What [`large_program`] prints: the same additions, in the same order, in Rust.
fn large_sums() -> String {
    let mut text = String::new();
    for number in 0..LARGE {
        let mut sum = f64::from(u32::try_from(number).unwrap_or(0));
        for i in 0..10 {
            for line in 0..LINES {
                let divisor: f64 = format!("{line}.7").parse().unwrap_or(0.0);
                sum += 0.1 * f64::from(i) * 0.5 / divisor;
            }
        }
        let _ = writeln!(text, "{sum}");
    }
    text
}

/// In a large release build, each module has a private copy of the small function its own call,
/// a large function called from another module is declared with all it promises about its
/// arguments, one that no other module calls is private, and the program prints the same bits. The
/// two modules that hold one of a function's two calls say that there is another. A panic lists
/// every call that led to it, across modules and in a copy.
#[test]
fn a_large_release_build_is_split() {
    build_runtime();
    let text = large_program();
    let mut session = Session::new();
    session.add_file("main.byn", &text).unwrap();
    let modules = session.compile_parts(None, Profile::Release, 8).unwrap();
    assert!(modules.len() > 1, "{} module(s)", modules.len());
    let copy = "define internal double @main.half(double ";
    assert!(modules.iter().all(|module| module.contains(copy)));
    let second = "  %result = call double @main.start(double ";
    let one_call = modules.iter().filter(|module| module.contains(second));
    assert_eq!(one_call.count(), 2);
    let declared = |module: &&String| module.contains("declare double @main.total_");
    let [module] = modules.iter().filter(declared).collect::<Vec<_>>()[..] else {
        panic!("`main` alone calls the large functions");
    };
    for number in 0..LARGE {
        let promised = format!(
            "declare double @main.total_{number}(ptr noalias nocapture readonly align 8 \
             dereferenceable(24) %a1, i64 %a2)\n"
        );
        let private = format!("define internal double @main.total_{number}(");
        assert!(
            module.contains(&promised) != module.contains(&private),
            "total_{number}"
        );
    }

    let directory = package("release_parts", &[("main.byn", &text)]).unwrap();
    let release = directory.join("release");
    let built = Command::new(BARYON)
        .args(["build", "--release"])
        .arg(directory.join("package"))
        .arg(&release)
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = Command::new(&release).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&ran.stdout), large_sums());

    let ran = Command::new(&release).arg("past").output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    let report = stderr(&ran);
    let calls = report
        .lines()
        .filter(|line| line.contains(" at ") && line.contains("main.byn:"));
    let calls: Vec<&str> = calls
        .filter_map(|line| line.trim().split(" at ").next())
        .collect();
    let last = format!("main.total_{}", LARGE - 1);
    assert_eq!(calls, ["main.main", &last, "main.item"], "{report}");
}

/// A small release build that is mostly the library's code is split too: the program's own
/// functions and the generic ones stay together in one module, and it prints what a debug build
/// does.
#[test]
fn a_small_release_build_splits_the_librarys_code() {
    build_runtime();
    let text = "\
class Trade(Struct):
    symbol: str
    price: f64
    volume: i64


def dear(trades: DataFrame[Trade], price: f64) -> DataFrame[Trade]:
    return trades[trades.price > price]


def main() -> Raises[None, OSError | ValueError]:
    trades: DataFrame[Trade] = DataFrame.read_csv(\"trades.csv\")
    print(dear(trades, 100.0))
    print(trades.groupby(\"symbol\").price.mean())
";
    let mut session = Session::new();
    session.add_file("main.byn", text).unwrap();
    let modules = session.compile_parts(None, Profile::Release, 8).unwrap();
    assert!(modules.len() > 1, "{} module(s)", modules.len());
    for own in [
        "@main.main(",
        "@main.dear(",
        "@\"<std>.frames.masked[f64]\"(",
    ] {
        let defines = |line: &str| line.starts_with("define ") && line.contains(own);
        let holders: Vec<usize> = (modules.iter().enumerate())
            .filter(|(_, module)| module.lines().any(defines))
            .map(|(number, _)| number)
            .collect();
        assert!(holders.contains(&0), "{own} is in {holders:?}");
    }

    let directory = package("library_parts", &[("main.byn", text)]).unwrap();
    let rows = "symbol,price,volume\nA,101.5,3\nB,99.0,4\nA,102.5,5\n";
    std::fs::write(directory.join("trades.csv"), rows).unwrap();
    let builds: [(&str, &[&str]); 2] =
        [("debug", &["build"]), ("release", &["build", "--release"])];
    let printed = builds.map(|(name, arguments)| {
        let executable = directory.join(name);
        let built = Command::new(BARYON)
            .args(arguments)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()
            .unwrap();
        assert!(built.status.success(), "{}", stderr(&built));
        let ran = Command::new(&executable)
            .current_dir(&directory)
            .output()
            .unwrap();
        assert!(ran.status.success(), "{}", stderr(&ran));
        String::from_utf8(ran.stdout).unwrap()
    });
    assert!(printed[0].contains("102.0"), "{}", printed[0]);
    assert_eq!(printed[0], printed[1]);
}
