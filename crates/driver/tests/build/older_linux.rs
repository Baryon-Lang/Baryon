//! A program built on a new Linux starts on an older one: it asks glibc for no function and no
//! version of one younger than 2.34, the oldest glibc that Baryon itself needs (issue #3879).

use super::{BARYON, build_runtime, package, stderr};
use std::io;
use std::path::Path;
use std::process::Command;
use std::{fs, str};

/// Calls every function that a glibc up to 2.44 has a version of younger than 2.34, with numbers
/// that depend on how the program is started, so that a release build keeps the calls, and starts
/// another program, for which Rust's standard library uses functions of glibc 2.39.
const PROGRAM: &str = r#""""Functions of the C library that have several versions."""

import math
import subprocess
import sys


def small(x: f32, y: f32):
    print(x % y, math.fmod(x, y), math.hypot(x, y))
    print(math.acosh(x), math.atanh(1 / x), math.gamma(x))


def main() -> Raises[None, OSError]:
    unknown = float(len(sys.argv))
    x = unknown * 7.5
    print(x % 2.0, math.fmod(-x, 2.0), math.hypot(x, 4.0), abs(complex(x, 4.0)))
    print(-x % -math.inf, -0.0 * unknown % 2.0, math.inf * unknown % 2.0)
    small(f32(x), 2.0)
    print(subprocess.run(["echo", "started"]).returncode)
"#;

/// What [`PROGRAM`] prints.
const OUTPUT: &str = "\
1.5 -1.5 8.5 8.5
-7.5 0.0 nan
1.5 1.5 7.7620873
2.7035758 0.134132 1871.2542
started
0
";

/// The versions of glibc, as the numbers after `GLIBC_2.`, that the program at `path` asks for.
fn versions(path: &Path) -> io::Result<Vec<u32>> {
    let bytes = fs::read(path)?;
    let name = b"GLIBC_2.";
    Ok(bytes
        .windows(name.len())
        .enumerate()
        .filter(|(_, window)| window == name)
        .filter_map(|(at, _)| {
            let rest = &bytes[at + name.len()..];
            let digits = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
            str::from_utf8(&rest[..digits]).ok()?.parse().ok()
        })
        .collect())
}

/// A debug and a release build print the same numbers and ask for glibc 2.34 at most, whatever
/// this computer has.
#[test]
fn a_program_asks_for_no_younger_glibc_than_baryon() {
    build_runtime();
    let directory = package("older-linux", &[("main.byn", PROGRAM)]).unwrap();
    let program = directory.join("program");
    for mode in [&[][..], &["--release"][..]] {
        let build = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&program)
            .output()
            .unwrap();
        assert!(build.status.success(), "{}", stderr(&build));
        let run = Command::new(&program).output().unwrap();
        assert!(run.status.success(), "{}", stderr(&run));
        assert_eq!(str::from_utf8(&run.stdout), Ok(OUTPUT));
        if cfg!(all(target_os = "linux", target_env = "gnu")) {
            let versions = versions(&program).unwrap();
            assert!(versions.contains(&34), "{versions:?}");
            assert!(
                versions.iter().all(|&version| version <= 34),
                "{versions:?}"
            );
        }
    }
}
