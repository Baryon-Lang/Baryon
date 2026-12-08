//! Signs on number literals built and run: a run of signs, `--1.5` (roadmap 1.9.155), and
//! `i64`'s smallest value written as a literal, `-9223372036854775808` (roadmap 1.9.156).
//! Each program prints what CPython prints for the same program.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// Each `-` in a run of signs flips the sign and `+` keeps it, alone or inside a larger
/// expression; the smallest `i64` is a literal, which `+ 1` moves back into range.
#[test]
fn signs_on_literals_build_and_run() {
    let program = r"
def main():
    x = --1.5
    print(x)
    print(3.0 - --1.5)
    print(- -3, -+-2, +-4.0)
    smallest = -9223372036854775808
    print(smallest)
    print(smallest + 1)
";
    let directory = package("signed-literals", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "1.5\n1.5\n3 2 -4.0\n-9223372036854775808\n-9223372036854775807\n"
    );
}
