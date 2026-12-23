//! `os.path` built and run (decision 0036, amended 2026-12-23, roadmap 1.7.92).
//! `os.path.getsize` is in the `paths` tests.

use super::examples::prints;

/// The parts of a path, the joins and the questions, for paths of every shape.
#[test]
fn os_path_answers_as_python_does() {
    prints(
        "os-path",
        include_str!("../fixtures/os_path/paths.byn"),
        include_str!("../fixtures/os_path/paths.txt"),
    )
    .unwrap();
}

/// A `Path` is taken wherever a `str` is, the module and its functions come by each form of
/// import, and `abspath` and `expanduser` start from the current directory and `HOME`.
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
    home = os.getenv("HOME", "").rstrip("/")
    print(osp.expanduser("~/b") == (home + "/b" if home != "" else "~/b"))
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
True
",
    )
    .unwrap();
}
