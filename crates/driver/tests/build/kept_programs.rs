//! `baryon run` keeps the program it built and starts it again when nothing has changed (roadmap
//! 2.40): the second run gives the same output, status and warnings as the first, whatever was
//! changed builds again, and nothing that happens to the kept files can fail a run. Which files are
//! kept and removed is tested beside the code, in `src/kept/tests.rs`.
//!
//! To see that a run started a kept program, a test puts another program in its place, one that
//! prints `kept`.

use super::{BARYON, Scratch, build_runtime, package};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};
use std::{fs, io, thread};

/// A package with its own cache folder.
struct Run {
    /// The directory of the package and the cache, removed with this.
    _directory: Scratch,
    /// The package.
    package: PathBuf,
    /// The cache folder.
    cache: PathBuf,
}

impl Run {
    /// The package whose `main.byn` holds `text`, in a directory named after `name`.
    fn new(name: &str, text: &str) -> io::Result<Self> {
        let directory = package(name, &[("main.byn", text)])?;
        build_runtime();
        let cache = directory.join("cache");
        let _ = fs::remove_dir_all(&cache);
        fs::create_dir(&cache)?;
        fs::set_permissions(&cache, fs::Permissions::from_mode(0o700))?;
        Ok(Self {
            package: directory.join("package"),
            cache,
            _directory: directory,
        })
    }

    /// `baryon run` with `options`, ready to start.
    fn command(&self, options: &[&str]) -> Command {
        let mut command = Command::new(BARYON);
        command
            .arg("run")
            .args(options)
            .arg(&self.package)
            .env("XDG_CACHE_HOME", &self.cache);
        command
    }

    /// What `baryon run` with `options` prints to standard output.
    fn prints(&self, options: &[&str]) -> io::Result<String> {
        let ran = self.command(options).output()?;
        let printed = String::from_utf8_lossy(&ran.stdout).into_owned();
        assert_eq!(ran.status.code(), Some(0), "{ran:?}");
        Ok(printed)
    }

    /// Everything in the folder of kept programs.
    fn kept(&self) -> io::Result<Vec<PathBuf>> {
        fs::read_dir(self.cache.join("baryon/run"))?
            .map(|entry| Ok(entry?.path()))
            .collect()
    }

    /// Puts a program that prints `kept` in the place of every kept one.
    fn mark(&self) -> io::Result<()> {
        for place in self.kept()? {
            let program = place.join("program");
            fs::remove_file(&program)?;
            fs::write(&program, "#!/bin/sh\necho kept\n")?;
            fs::set_permissions(&program, fs::Permissions::from_mode(0o755))?;
        }
        Ok(())
    }

    /// Writes `text` into the file `name` of the package.
    fn write(&self, name: &str, text: &str) -> io::Result<()> {
        fs::write(self.package.join(name), text)
    }
}

/// A program that prints `word`.
fn printing(word: &str) -> String {
    format!("def main():\n    print(\"{word}\")\n")
}

#[test]
fn an_unchanged_package_is_not_built_again() -> io::Result<()> {
    let run = Run::new("kept-unchanged", &printing("built"))?;
    assert_eq!(run.prints(&[])?, "built\n");
    assert_eq!(run.kept()?.len(), 1);
    run.mark()?;
    assert_eq!(run.prints(&[])?, "kept\n");
    // The same text written again is the same package.
    run.write("main.byn", &printing("built"))?;
    assert_eq!(run.prints(&[])?, "kept\n");
    // `--timings` is asked for the times of a build.
    assert_eq!(run.prints(&["--timings"])?, "built\n");
    Ok(())
}

#[test]
fn whatever_changes_a_build_builds_again() -> io::Result<()> {
    let run = Run::new("kept-changed", &printing("built"))?;
    run.prints(&[])?;
    run.mark()?;
    assert_eq!(run.prints(&["--release"])?, "built\n");
    run.write("main.byn", &printing("other"))?;
    assert_eq!(run.prints(&[])?, "other\n");
    run.write("main.byn", &printing("built"))?;
    assert_eq!(run.prints(&[])?, "kept\n");
    // A file nothing imports today is still a file an import could find.
    run.write("helper.byn", "N: Final = 1\n")?;
    assert_eq!(run.prints(&[])?, "built\n");
    fs::remove_file(run.package.join("helper.byn"))?;
    assert_eq!(run.prints(&[])?, "kept\n");
    let elsewhere = run.command(&[]).env("LIBRARY_PATH", "/nowhere").output()?;
    assert_eq!(elsewhere.stdout, b"built\n");
    Ok(())
}

#[test]
fn a_kept_program_behaves_as_a_new_one() -> io::Result<()> {
    let run = Run::new(
        "kept-behaves",
        "\
import sys
from warnings import warn


def main() -> Raises[None, OSError]:
    warn(\"careful\")
    print(sys.argv[1:], sys.stdin.read())
    assert len(sys.argv) > 9, \"too few\"
",
    )?;
    let ran = || -> io::Result<Output> {
        let mut command = run.command(&[]);
        command.args(["--", "one", "two words"]);
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        io::Write::write_all(&mut child.stdin.take().unwrap(), b"typed\n")?;
        child.wait_with_output()
    };
    let (first, second) = (ran()?, ran()?);
    assert_eq!(first.stdout, b"['one', 'two words'] typed\n\n");
    assert_eq!(first.status.code(), Some(101));
    let told = String::from_utf8_lossy(&first.stderr);
    assert!(told.contains("UserWarning: careful"), "{told}");
    assert!(told.contains("main.byn:8:5"), "{told}");
    assert_eq!(second.stdout, first.stdout);
    assert_eq!(second.status, first.status);
    assert_eq!(String::from_utf8_lossy(&second.stderr), told);
    Ok(())
}

/// A special method that is never called is told on standard error by the run that builds and by
/// the one that starts the kept program, and by `baryon build` (roadmap 1.7.180). The output and
/// the exit status are the program's. Without such a method nothing is said.
#[test]
fn a_method_that_is_never_called_is_told_by_each_run() -> io::Result<()> {
    let text = "\
class Sample(Struct):
    mass: float

    def __post_init__(self) -> None:
        assert self.mass > 0.0


def main():
    print(Sample(-1.0))
";
    let run = Run::new("kept-never-called", text)?;
    let (first, second) = (run.command(&[]).output()?, run.command(&[]).output()?);
    let told = "warning: `__post_init__` is never called
 --> main.byn:4:9
  |
4 |     def __post_init__(self) -> None:
  |         ^^^^^^^^^^^^^ Python calls it by itself, Baryon does not
  = note: write `__init__`, which can check and compute: see `__init__` in the reference's page on \
                structs

";
    for ran in [&first, &second] {
        assert_eq!(ran.stdout, b"Sample(mass=-1.0)\n");
        assert_eq!(ran.status.code(), Some(0));
        assert_eq!(String::from_utf8_lossy(&ran.stderr), told);
    }
    run.mark()?;
    let kept = run.command(&[]).output()?;
    assert_eq!(kept.stdout, b"kept\n");
    assert_eq!(String::from_utf8_lossy(&kept.stderr), told);
    let output = run.cache.join("program");
    let built = Command::new(BARYON)
        .arg("build")
        .args([&run.package, &output])
        .output()?;
    let report = String::from_utf8_lossy(&built.stderr);
    assert_eq!(
        report,
        format!("{told}built {} from 1 file(s)\n", output.display())
    );
    assert_eq!(built.status.code(), Some(0));
    run.write("main.byn", &text.replace("__post_init__", "check"))?;
    assert_eq!(run.command(&[]).output()?.stderr, b"");
    Ok(())
}

/// A program is kept while it runs, not after: one that is stopped with Ctrl-C is kept too.
#[test]
fn a_program_is_kept_while_it_runs() -> io::Result<()> {
    let text = "\
import sys


def main() -> Raises[None, OSError]:
    print(\"built\", len(sys.stdin.read()))
";
    let run = Run::new("kept-running", text)?;
    let mut child = run
        .command(&[])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let started = Instant::now();
    let whole = |place: &PathBuf| !place.to_string_lossy().contains("writing-");
    while !(run.cache.join("baryon/run").exists() && run.kept()?.iter().any(whole)) {
        assert!(started.elapsed() < Duration::from_mins(1), "never kept");
        thread::sleep(Duration::from_millis(5));
    }
    assert!(child.try_wait()?.is_none(), "it waits for its input");
    drop(child.stdin.take());
    assert_eq!(child.wait_with_output()?.stdout, b"built 0\n");
    Ok(())
}

#[test]
fn a_package_with_errors_is_never_kept() -> io::Result<()> {
    let run = Run::new("kept-errors", "def main():\n    print(missing)\n")?;
    for _ in 0..2 {
        let ran = run.command(&[]).output()?;
        assert_eq!(ran.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&ran.stderr).contains("undefined name `missing`"));
    }
    assert!(run.kept()?.is_empty());
    Ok(())
}

#[test]
fn several_runs_at_once_all_work_and_keep_one_program() -> io::Result<()> {
    let run = Run::new("kept-together", &printing("built"))?;
    let together: Vec<_> = (0..6)
        .map(|_| run.command(&[]).stdout(Stdio::piped()).spawn())
        .collect::<io::Result<_>>()?;
    for child in together {
        assert_eq!(child.wait_with_output()?.stdout, b"built\n");
    }
    assert_eq!(run.kept()?.len(), 1);
    run.mark()?;
    assert_eq!(run.prints(&[])?, "kept\n");
    Ok(())
}

#[test]
fn a_run_stopped_halfway_leaves_nothing_that_runs() -> io::Result<()> {
    let run = Run::new("kept-stopped", &printing("built"))?;
    for wait in [5, 40, 80, 120, 160, 200] {
        let mut child = run.command(&[]).stdout(Stdio::null()).spawn()?;
        thread::sleep(Duration::from_millis(wait));
        child.kill()?;
        child.wait()?;
        assert_eq!(run.prints(&[])?, "built\n");
        let whole = |place: &PathBuf| !place.to_string_lossy().contains("writing-");
        for place in run.kept()?.into_iter().filter(whole) {
            fs::remove_dir_all(place)?;
        }
    }
    Ok(())
}

#[test]
fn a_source_changed_during_the_build_is_built_by_the_next_run() -> io::Result<()> {
    let run = Run::new("kept-meanwhile", &printing("old"))?;
    let child = run.command(&[]).stdout(Stdio::piped()).spawn()?;
    thread::sleep(Duration::from_millis(30));
    run.write("main.byn", &printing("new"))?;
    child.wait_with_output()?;
    assert_eq!(run.prints(&[])?, "new\n");
    run.write("main.byn", &printing("old"))?;
    assert_eq!(run.prints(&[])?, "old\n");
    Ok(())
}

#[test]
fn a_cache_folder_that_cannot_be_used_only_means_a_build() -> io::Result<()> {
    let run = Run::new("kept-unusable", &printing("built"))?;
    run.prints(&[])?;
    run.mark()?;
    // Another user may write to the folder.
    let shared = |mode| fs::set_permissions(&run.cache, fs::Permissions::from_mode(mode));
    shared(0o777)?;
    assert_eq!(run.prints(&[])?, "built\n");
    shared(0o700)?;
    assert_eq!(run.prints(&[])?, "kept\n");
    // A file is where the folder should be, and there is no home at all.
    let file = run.cache.join("file");
    fs::write(&file, "")?;
    let with = |cache: &Path| run.command(&[]).env("XDG_CACHE_HOME", cache).output();
    assert_eq!(with(&file)?.stdout, b"built\n");
    assert_eq!(with(&file.join("below"))?.stdout, b"built\n");
    let homeless = run
        .command(&[])
        .env_remove("XDG_CACHE_HOME")
        .env_remove("HOME")
        .output()?;
    assert_eq!(homeless.stdout, b"built\n");
    // A kept program that cannot start is built.
    let program = run.kept()?[0].join("program");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o644))?;
    assert_eq!(run.prints(&[])?, "built\n");
    Ok(())
}
