//! `os.path` built and run (decision 0036, amended 2026-12-23, roadmap 1.7.92).
//! `os.path.getsize` is in the `paths` tests.

use super::examples::prints;
use super::{baryon_build, package, program_command, stderr};
use std::io;

/// The parts of a path, the joins and the questions, for paths of every shape. One of them is
/// `../a`, so the program runs in a folder inside the test's own: above that one is the folder for
/// temporary files, where anyone may have an `a`.
#[test]
fn os_path_answers_as_python_does() -> io::Result<()> {
    let program = include_str!("../fixtures/os_path/paths.byn");
    let directory = package("os-path", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let inside = directory.join("inside");
    std::fs::create_dir(&inside)?;
    let ran = program_command(&executable).current_dir(inside).output()?;
    assert_eq!(stderr(&ran), "");
    let expected = include_str!("../fixtures/os_path/paths.txt");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), expected);
    Ok(())
}

/// A `Path` is taken wherever a `str` is, the module and its functions come by each form of
/// import, and `abspath` starts from the current directory.
const PLACES: &str = r#"
import os
import os.path as osp
from os import path
from pathlib import Path


def main() -> Raises[None, OSError]:
    file = Path("runs") / "a.csv"
    print(osp.join(file, "x"), path.join(file, "x", "y"), osp.basename(file), osp.dirname(file))
    print(osp.split(file), osp.splitext(file), osp.isabs(file), osp.normpath(file))
    print(osp.exists(file), osp.isfile(file), osp.isdir(file), osp.expanduser(file))
    here = os.getcwd()
    print(osp.abspath("runs/../b") == osp.join(here, "b"), osp.abspath("/a//b/.."))
    print(osp.abspath(file) == osp.join(here, "runs", "a.csv"))
"#;

#[test]
fn os_path_takes_a_path_and_comes_by_every_import() {
    prints(
        "os-path-places",
        PLACES.trim_start(),
        "\
runs/a.csv/x runs/a.csv/x/y a.csv runs
('runs', 'a.csv') ('runs/a', '.csv') False runs/a.csv
False False False runs/a.csv
True /a
True
",
    )
    .unwrap();
}

/// Paths with a `~` at the start, in the middle and before another user's name.
const HOMES: &str = r#"
import os.path


def main():
    print(os.path.expanduser("~"), os.path.expanduser("~/x"), os.path.expanduser("a/~"))
    print(os.path.expanduser("~ada/x"))
"#;

/// `expanduser` for each kind of `HOME`, as Python expands it: a home with a slash at its end,
/// the root, one set but empty, which Python reads as the root, and none, which leaves the path.
#[test]
fn expanduser_takes_every_home() -> io::Result<()> {
    let directory = package("os-path-homes", &[("main.byn", HOMES.trim_start())])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    for (home, expected) in [
        (Some("/home/ada"), "/home/ada /home/ada/x a/~\n~ada/x\n"),
        (Some("/home/ada/"), "/home/ada /home/ada/x a/~\n~ada/x\n"),
        (Some("/"), "/ /x a/~\n~ada/x\n"),
        (Some(""), "/ /x a/~\n~ada/x\n"),
        (None, "~ ~/x a/~\n~ada/x\n"),
    ] {
        let mut command = program_command(&program);
        match home {
            Some(home) => command.env("HOME", home),
            None => command.env_remove("HOME"),
        };
        let output = command.output()?;
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{home:?}"
        );
    }
    Ok(())
}
