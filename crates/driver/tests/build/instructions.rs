//! How much work a program does, counted in machine instructions. A test that compares two times
//! fails on a machine that is busy during one of them; the number of instructions is the same on
//! every run of the same program, whatever runs beside it.

use super::{baryon_build, package, stderr};
use std::io;
use std::path::Path;
use std::process::Command;

/// Two parts of a program and how many times the work of the first the second may take.
pub(super) struct Limit {
    /// The part that is known to be short.
    pub(super) usual: &'static str,
    /// The part under test.
    pub(super) tested: &'static str,
    /// The most that `tested` may take, in times of `usual`.
    pub(super) times: f64,
}

/// Builds `program` as the package `name` and compares its parts, as [`compare_parts`] does.
///
/// # Errors
///
/// When writing the package or starting `baryon`, the program or Valgrind fails.
pub(super) fn compare(name: &str, program: &str, limits: &[Limit]) -> io::Result<()> {
    let directory = package(name, &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    compare_parts(&executable, limits)
}

/// Runs each part named in `limits`, the only argument of the program `executable`, in the folder
/// that holds the program, to compare their instructions. `nothing`, a part every such program
/// ignores, says how many the start takes, which are left out.
///
/// Valgrind counts them, on every thread. Where it is missing, as on a Mac, the parts only run: the
/// code under test is Baryon's own library, which takes the same steps on every system.
///
/// # Errors
///
/// When the program or Valgrind cannot be started.
pub(super) fn compare_parts(executable: &Path, limits: &[Limit]) -> io::Result<()> {
    let start = instructions(executable, "nothing")?;
    for limit in limits {
        let usual = instructions(executable, limit.usual)?;
        let tested = instructions(executable, limit.tested)?;
        let (Some(start), Some(usual), Some(tested)) = (start, usual, tested) else {
            continue;
        };
        assert!(usual > start, "`{}` does nothing", limit.usual);
        let times = (tested - start) / (usual - start);
        assert!(
            times < limit.times,
            "`{}` takes {times:.1} times the instructions of `{}`, and may take {}",
            limit.tested,
            limit.usual,
            limit.times
        );
    }
    Ok(())
}

/// The number of instructions that `executable` runs for `part`, or `None` without Valgrind.
///
/// # Errors
///
/// When the program or Valgrind cannot be started.
fn instructions(executable: &Path, part: &str) -> io::Result<Option<f64>> {
    let there = Command::new("valgrind")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success());
    let mut command = if there {
        let mut command = Command::new("valgrind");
        command
            .args(["--tool=cachegrind", "--cache-sim=no"])
            .arg("--cachegrind-out-file=/dev/null")
            .arg(executable);
        command
    } else {
        Command::new(executable)
    };
    if let Some(folder) = executable.parent() {
        command.current_dir(folder);
    }
    let ran = command.arg(part).output()?;
    assert!(ran.status.success(), "{part}: {}", stderr(&ran));
    if !there {
        return Ok(None);
    }
    let report = stderr(&ran);
    let count = report
        .lines()
        .find_map(|line| line.split_once("I refs:"))
        .and_then(|(_, count)| count.trim().replace(',', "").parse().ok());
    assert!(count.is_some(), "no count in {report}");
    Ok(count)
}
