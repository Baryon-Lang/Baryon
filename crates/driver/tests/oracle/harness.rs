//! Shared build and execution helpers for the oracle differential test suites
//! (`crates/driver/tests/oracle/`).
//!
//! Each suite writes temporary Baryon packages into a unique scratch directory under the system
//! temporary folder, compiles `libruntime.a` once per test run, builds the package with `baryon
//! build`, and runs the compiled executable against pre-computed oracle fixtures.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::{Mutex, Once, PoisonError};

/// The `baryon` executable built by Cargo for this integration test target.
const BARYON: &str = env!("CARGO_BIN_EXE_baryon");

/// Builds `libruntime.a` once next to `baryon`, where `baryon build` looks for it.
///
/// `cargo test` compiles `runtime` only as an `rlib`, not as the static archive linked into
/// compiled programs.
///
/// # Panics
///
/// Panics if building `runtime` fails or `libruntime.a` is missing next to `baryon`.
fn build_runtime() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let built = Command::new(env!("CARGO"))
            .args(["build", "--quiet", "--package", "runtime"])
            .status()
            .is_ok_and(|status| status.success());
        assert!(built, "building the runtime failed");
        assert!(
            Path::new(BARYON).with_file_name("libruntime.a").is_file(),
            "the runtime archive is not next to `baryon`"
        );
    });
}

/// A test's scratch directory, removed when dropped unless the test is panicking so failures
/// leave their generated Baryon package and compiled executable behind for inspection.
pub(crate) struct Scratch(
    /// The scratch directory path.
    PathBuf,
);

impl std::ops::Deref for Scratch {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Scratch {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

/// Creates a scratch package directory holding `files` (each a relative path and source text)
/// under a process-unique directory named after `name`.
///
/// # Errors
///
/// Returns any I/O error raised while creating directories or writing files.
///
/// # Panics
///
/// Panics if two tests in the same oracle binary reuse the same `name`.
pub(crate) fn package(name: &str, files: &[(&str, &str)]) -> io::Result<Scratch> {
    static NAMES: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let fresh = NAMES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(name.to_owned());
    assert!(fresh, "two tests use the oracle package name `{name}`");
    let directory =
        std::env::temp_dir().join(format!("baryon-oracle-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&directory);
    for (path, text) in files {
        let target = directory.join("package").join(path);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(target, text)?;
    }
    Ok(Scratch(directory))
}

/// Runs `baryon build` on `directory/package` and returns the compiler output and executable path.
///
/// # Errors
///
/// Returns any I/O error raised while spawning `baryon`.
///
/// # Panics
///
/// Panics if building the runtime archive fails.
pub(crate) fn baryon_build(directory: &Path) -> io::Result<(Output, PathBuf)> {
    build_runtime();
    let program = directory.join("program");
    let output = Command::new(BARYON)
        .arg("build")
        .arg(directory.join("package"))
        .arg(&program)
        .output()?;
    Ok((output, program))
}

/// Copies `files` from `fixture_dir` into a fresh scratch directory, compiles `program` as
/// `main.byn`, runs the compiled executable in that scratch directory, and returns its output
/// alongside the [`Scratch`] guard.
///
/// # Errors
///
/// Returns an I/O error if copying fixtures, spawning `baryon build`, failing compilation, or
/// running the compiled program fails.
///
/// # Panics
///
/// Panics if `name` is reused within this test process or building the runtime archive fails.
pub(crate) fn run_program(
    name: &str,
    program: &str,
    fixture_dir: &Path,
    files: &[&str],
) -> io::Result<(Output, Scratch)> {
    let directory = package(name, &[("main.byn", program)])?;
    for file in files {
        let target = directory.join(file);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(fixture_dir.join(file), target)?;
    }
    let (built, executable) = baryon_build(&directory)?;
    if !built.status.success() {
        return Err(io::Error::other(format!(
            "baryon build failed for `{name}`:\n{}",
            stderr(&built)
        )));
    }
    let output = Command::new(&executable)
        .current_dir(&*directory)
        .output()?;
    Ok((output, directory))
}

/// Decodes `output.stderr` lossily as UTF-8.
pub(crate) fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}
