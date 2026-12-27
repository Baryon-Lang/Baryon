//! The small names of `os`, `os.path`, `sys` and `time` built and run (roadmap 1.7.155), against what
//! Python 3.13 prints for the same programs.

use super::{baryon_build, build_runtime, package, stderr};
use std::os::unix::fs::symlink;
use std::process::Command;
use std::time::{Duration, UNIX_EPOCH};
use std::{fs, io};

/// The clock of New York at 58 moments: its date and time, the text, and the moment again, with
/// the hour the clocks skip and the one they show twice. `TZ` holds the rule, which needs no zone
/// files.
#[test]
fn the_calendar_of_time_is_pythons() -> io::Result<()> {
    build_runtime();
    let program = include_str!("../fixtures/system_names/calendar.byn");
    let directory = package("time-calendar", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable)
        .env("TZ", "EST5EDT,M3.2.0,M11.1.0")
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/system_names/calendar.txt")
    );
    fs::remove_dir_all(&directory)
}

/// The constants, the numbers of the process and the machine, the times of a file, links, and
/// paths against each other.
#[test]
fn facts_of_the_system_and_of_files_are_pythons() -> io::Result<()> {
    build_runtime();
    let program = include_str!("../fixtures/system_names/facts.byn");
    let directory = package("system-facts", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let folder = directory.join("files");
    fs::create_dir(&folder)?;
    fs::write(folder.join("f.txt"), "hello")?;
    // 2024-02-29 12:34:56.789012345 UTC.
    let moment = UNIX_EPOCH + Duration::new(1_709_210_096, 789_012_345);
    fs::File::options()
        .write(true)
        .open(folder.join("f.txt"))?
        .set_modified(moment)?;
    symlink("f.txt", folder.join("l"))?;
    symlink("missing", folder.join("dead"))?;
    let ran = Command::new(&executable).current_dir(&folder).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        include_str!("../fixtures/system_names/facts.txt")
    );
    fs::remove_dir_all(&directory)
}
