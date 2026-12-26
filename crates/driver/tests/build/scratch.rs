//! The `scratch` module and `BARYON_SCRATCH` (roadmap 4.8.184): large arrays that do not fit in
//! memory lie on disk, only when the program or the person running it asks, and a folder that
//! cannot hold them is refused.

#[cfg(target_os = "linux")]
use super::{BARYON, build_runtime, package, stderr};
#[cfg(target_os = "linux")]
use std::io;
#[cfg(target_os = "linux")]
use std::process::{Command, Output};

use super::examples::prints;

/// The program of the reference page prints what the page says, also on a Mac, where the call does
/// nothing.
#[test]
fn the_reference_program_prints_what_the_page_says() {
    let page = include_str!("../../../../docs/reference/scratch.md");
    let mut blocks = page.split("```");
    let program = blocks
        .nth(1)
        .and_then(|block| block.strip_prefix("python\n"));
    let expected = blocks.nth(1).and_then(|block| block.strip_prefix("text\n"));
    prints(
        "scratch-reference",
        program.unwrap_or_default(),
        expected.unwrap_or("the page has no output"),
    )
    .unwrap();
}

/// Builds the program `text` and runs it once for each of `cases`: its argument and the value of
/// `BARYON_SCRATCH`, which `None` leaves unset.
///
/// # Errors
///
/// Fails when a file cannot be written or a program cannot be started.
#[cfg(target_os = "linux")]
fn runs(name: &str, text: &str, cases: &[(&str, Option<&str>)]) -> io::Result<Vec<Output>> {
    build_runtime();
    let directory = package(name, &[("main.byn", text)])?;
    let executable = directory.join("program");
    let built = Command::new(BARYON)
        .arg("build")
        .arg(directory.join("package"))
        .arg(&executable)
        .output()?;
    assert!(built.status.success(), "{}", stderr(&built));
    cases
        .iter()
        .map(|(argument, folder)| {
            let mut command = Command::new(&executable);
            command.arg(argument).env_remove("BARYON_SCRATCH");
            if let Some(folder) = folder {
                command.env("BARYON_SCRATCH", folder);
            }
            command.output()
        })
        .collect()
}

/// An array lies on disk when the program asks or the variable names a folder, and not when neither
/// does or the variable forbids it. A folder that the variable names and that cannot be used stops
/// the program before it starts.
#[cfg(target_os = "linux")]
#[test]
fn an_array_that_does_not_fit_lies_on_disk_when_asked() -> io::Result<()> {
    let outputs = runs(
        "scratch-full",
        include_str!("../fixtures/scratch/full.byn"),
        &[
            ("ask", None),
            ("no", Some("/var/tmp")),
            ("no", None),
            ("ask", Some("")),
            ("no", Some("/no/such/folder")),
        ],
    )?;
    let printed: Vec<_> = outputs
        .iter()
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .collect();
    let on_disk = "on disk True True\n0.0\n8192.5\n";
    let in_memory = "on disk False True\n0.0\n8192.5\n";
    let end = "on disk False\n140000000 ab\n";
    assert_eq!(printed[0], format!("{on_disk}8192.5\n{end}"));
    assert_eq!(printed[1], format!("{on_disk}{end}"));
    assert_eq!(printed[2], format!("{in_memory}{end}"));
    assert_eq!(printed[3], format!("{in_memory}8192.5\n{end}"));
    assert_eq!(printed[4], "");
    assert_eq!(
        stderr(&outputs[4]),
        "error: BARYON_SCRATCH: cannot keep arrays in `/no/such/folder`: No such file or \
         directory\n"
    );
    assert_eq!(outputs[4].status.code(), Some(1));
    Ok(())
}

/// Folders that do not exist, are held in memory or are none raise `OSError`, and an array that
/// fits neither in memory nor on disk stops the program with a message that says what to do.
#[cfg(target_os = "linux")]
#[test]
fn what_cannot_lie_on_disk_is_refused() -> io::Result<()> {
    let outputs = runs(
        "scratch-refused",
        include_str!("../fixtures/scratch/refused.byn"),
        &[("", None)],
    )?;
    assert_eq!(
        String::from_utf8_lossy(&outputs[0].stdout),
        "[Errno 2] No such file or directory: '/no/such/folder'\n\
         it is held in memory, so an array there would save none: '/dev/shm'\n\
         [Errno 20] Not a directory: '/proc/self/status'\n"
    );
    let error = stderr(&outputs[0]);
    assert!(
        error.starts_with(
            "panic: out of memory: an array of 1490.1 GiB does not fit, and `/var/tmp`, the folder \
             for large arrays, cannot hold it: it is larger than what is left. "
        ) && error.contains("; BARYON_SCRATCH names another folder\n"),
        "{error}"
    );
    assert_eq!(outputs[0].status.code(), Some(101));
    Ok(())
}
