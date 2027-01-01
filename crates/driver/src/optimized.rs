//! What `clang` does with a program's loops, for `baryon build --remarks` (roadmap 3.7).
//!
//! The executable is built as ever ([`link`](mod@crate::link)), and `clang` optimizes each module a
//! second time here, with the same options, to write down what it did. So a build without the flag
//! does nothing more than before, and one with it makes the same executable and takes longer.

use crate::link::{Clang, OPTIMIZE, Search, WITHOUT_SLP, clang_failure};
use driver::Optimized;
use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};

/// What makes `clang` write a record of the loops it changes, and the module it optimized as text.
/// The record is kept to the passes over loops, which takes it from megabytes to kilobytes.
const RECORD: &[&str] = &[
    "-fsave-optimization-record",
    "-foptimization-record-passes=^loop-(vectorize|unroll|idiom)$",
    "-g",
    "-Wno-override-module",
    "-fno-crash-diagnostics",
    "-S",
    "-emit-llvm",
];

/// Optimizes each of `modules` as a release build does, all at once, and returns what `clang` wrote
/// of each.
///
/// # Errors
///
/// Fails with a message when `clang` is missing or fails, or when a file cannot be written or
/// read.
pub(crate) fn read(modules: &[String]) -> Result<Vec<Optimized>, String> {
    let clang = Search::start().found()?;
    let scratch = crate::scratch::create("remarks")?;
    let mut started = Vec::new();
    for (index, module) in modules.iter().enumerate() {
        started.push(start(&clang, scratch.path(), index, module));
    }
    // Every `clang` is waited for, even after one fails, so none outlives the scratch directory.
    let finished: Vec<Result<Optimized, String>> = started
        .into_iter()
        .enumerate()
        .map(|(index, started)| {
            let (mut command, child) = started?;
            let failed = |error| format!("{}: {error}", clang.name);
            let finished = child.wait_with_output().map_err(failed)?;
            if !finished.status.success() {
                let again = command.arg(WITHOUT_SLP).output().map_err(failed)?;
                if !again.status.success() {
                    clang_failure(&clang.name, &finished)?;
                }
            }
            let text = |kind: &str| {
                let path = scratch.path().join(format!("module{index}.{kind}"));
                fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))
            };
            Ok(Optimized {
                record: text("yaml")?,
                module: text("optimized.ll")?,
            })
        })
        .collect();
    finished.into_iter().collect()
}

/// Writes `module`, the one at `index`, into `scratch` and starts `clang` on it.
///
/// # Errors
///
/// Fails with a message when the module cannot be written or `clang` cannot be started.
fn start(
    clang: &Clang,
    scratch: &Path,
    index: usize,
    module: &str,
) -> Result<(Command, Child), String> {
    let source = scratch.join(format!("module{index}.ll"));
    fs::write(&source, clang.accepted(module).as_bytes())
        .map_err(|error| format!("{}: {error}", source.display()))?;
    let record = scratch.join(format!("module{index}.yaml"));
    let mut command = Command::new(&clang.name);
    command
        .args(OPTIMIZE)
        .args(RECORD)
        .arg(format!("-foptimization-record-file={}", record.display()))
        .arg(&source)
        .arg("-o")
        .arg(scratch.join(format!("module{index}.optimized.ll")))
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let child = command
        .spawn()
        .map_err(|error| format!("{}: {error}", clang.name))?;
    Ok((command, child))
}
