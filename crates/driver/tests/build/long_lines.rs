//! Source lines longer than the debug information can count (roadmap 1.9.2260, issue #3381): LLVM
//! keeps a column in 16 bits and refuses one past 65,535, which a table of many thousand numbers
//! written on one line reaches.

use super::{BACKTRACE, baryon_build, package, stderr};
use std::process::Command;

/// A program with calls past the last column builds and runs. The calls a panic lists give such a
/// place by its line alone.
#[test]
fn a_line_past_the_last_column_builds() {
    let text = "x".repeat(70_000);
    let program = format!(
        "def pick(values: list[int], i: int) -> int:\n    return values[i]\n\n\n\
         def main():\n    n = 1\n    \
         print(len(\"{text}\"), pick([4, 5], n))\n    \
         print(len(\"{text}\"), pick([4, 5], n + 1))\n"
    );
    let directory = package("long_lines", &[("main.byn", &program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(ran.status.code(), Some(101));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "70000 5\n");
    let root = directory.join("package").canonicalize().unwrap();
    let file = root.join("main.byn").display().to_string();
    let calls = format!("{BACKTRACE}  main.main at {file}:8\n  main.pick at {file}:2:19\n");
    assert!(stderr(&ran).contains(&calls), "{}", stderr(&ran));
}
